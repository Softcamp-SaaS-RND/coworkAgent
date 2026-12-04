//! 에이전트 폴더 보기 — 보낸 대화는 상대 PC 에 묻고(폴더 보기 허용 에이전트 · 받은 대화만), 받은 대화는 이 PC 폴더를 바로 읽는다.
//! 이전 버전 상대는 묻지 않는다 · Pong 깃발은 각자 자기 뜻.
mod common;
use an_core::agents;
use an_core::browse::{BrowseError, CHUNK, MAX_FILE};
use an_core::chat::{self, Author, Conversation, Dir, State};
use an_net::identity::Identity;
use an_net::proto::{Request, Response};
use std::path::PathBuf;
use std::time::Duration;

struct Two {
    a: common::Side,
    b: common::Side,
    /// A 쪽 B 의 id.
    b_id: i64,
    /// B 의 에이전트 `review` 작업 폴더.
    work: PathBuf,
    /// B 의 에이전트 id.
    agent: i64,
}

async fn two(tag: &str) -> Two {
    let a = common::side(&format!("{tag}-a"), Duration::ZERO).await;
    let b = common::side(&format!("{tag}-b"), Duration::ZERO).await;
    let (b_id, _) = common::pair(&a, &b).await;
    let work = std::env::temp_dir().join(format!("an-agent-files-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(work.join("src")).unwrap();
    std::fs::write(work.join("README.md"), "# 안녕\n").unwrap();
    std::fs::write(work.join(".env"), "TOKEN=x").unwrap();
    std::fs::write(work.join("src/main.rs"), "fn main() {}\n").unwrap();
    let agent = agents::add(&common::db(&b), "review", &work.to_string_lossy(), "").unwrap().id;
    Two { a, b, b_id, work, agent }
}

/// A 가 B 의 review 에 묻고 답을 받은 대화(A = 보낸 대화).
async fn asked(t: &Two) -> Conversation {
    let (c, _) = t.a.chat.send(t.b_id, "review", None, "질문").await.unwrap();
    common::eventually(|| {
        chat::messages(&common::db(&t.a), c.id)
            .unwrap()
            .iter()
            .any(|m| m.author == Author::Agent && m.state == State::Done)
    })
    .await;
    c
}

/// B 쪽 같은 uuid 대화(받은 대화).
fn mirror(t: &Two, uuid: &str) -> Conversation {
    chat::list(&common::db(&t.b)).unwrap().into_iter().find(|c| c.uuid == uuid && c.dir == Dir::In).unwrap()
}

fn code<T: std::fmt::Debug>(r: Result<T, BrowseError>) -> &'static str {
    r.err().map_or("ok", |e| e.code())
}

fn names(l: &an_core::browse::Listing) -> Vec<&str> {
    l.entries.iter().map(|e| e.name.as_str()).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn remote_list_and_read_when_allowed() {
    let t = two("fl-ok").await;
    let c = asked(&t).await;
    assert_eq!(code(t.a.chat.conv_files(c.id, "").await), "files_off", "기본 끔");
    assert_eq!(code(t.a.chat.conv_file(c.id, "README.md").await), "files_off");
    agents::set_browse(&common::db(&t.b), t.agent, true).unwrap();
    let l = t.a.chat.conv_files(c.id, "").await.unwrap();
    assert_eq!(names(&l), ["src", "README.md"], ".env 는 빠진다");
    assert_eq!(names(&t.a.chat.conv_files(c.id, "src").await.unwrap()), ["main.rs"]);
    let f = t.a.chat.conv_file(c.id, "README.md").await.unwrap();
    assert_eq!(String::from_utf8(f.bytes).unwrap(), "# 안녕\n");
    // 여러 조각(끝 조각은 짧다) — 바이트 그대로.
    let big: Vec<u8> = (0..(CHUNK * 3 + 5)).map(|i| (i % 251) as u8).collect();
    std::fs::write(t.work.join("big.bin"), &big).unwrap();
    let f = t.a.chat.conv_file(c.id, "big.bin").await.unwrap();
    assert_eq!((f.size, f.bytes == big), (big.len() as u64, true));
    std::fs::write(t.work.join("huge.txt"), vec![b'x'; MAX_FILE as usize + 1]).unwrap();
    assert_eq!(code(t.a.chat.conv_file(c.id, "huge.txt").await), "too_large");
    for bad in ["../x", ".env", "src/../.env", "C:/Windows/win.ini", "nope.txt"] {
        assert_eq!(code(t.a.chat.conv_file(c.id, bad).await), "files_denied", "{bad}");
    }
    // 목록 · 조각은 화면 변경 신호를 내지 않는다(B 쪽).
    let before = t.b.events.lock().unwrap().len();
    let _ = t.a.chat.conv_files(c.id, "").await.unwrap();
    let after = t.b.events.lock().unwrap().iter().skip(before).filter(|e| matches!(e, an_net::node::PeerEvent::Changed { .. })).count();
    assert_eq!(after, 0, "폴더 보기는 대화 변경이 아니다");
}

/// 긴 이름 1,000개 — 페이지로 나눠 받아도 다 온다(프레임 한도 안).
#[tokio::test(flavor = "multi_thread")]
async fn remote_list_pages_under_frame() {
    let t = two("fl-page").await;
    let c = asked(&t).await;
    agents::set_browse(&common::db(&t.b), t.agent, true).unwrap();
    let d = t.work.join("many");
    std::fs::create_dir(&d).unwrap();
    for i in 0..1001 {
        std::fs::write(d.join(format!("{i:04}-{}.txt", "가".repeat(60))), "").unwrap();
    }
    let l = t.a.chat.conv_files(c.id, "many").await.unwrap();
    assert_eq!((l.entries.len(), l.more), (1000, true));
    assert!(l.entries[999].name.starts_with("0999-"));
}

/// 받은 대화(이 PC 에이전트) — 옵션과 무관하게 바로 읽는다.
#[tokio::test(flavor = "multi_thread")]
async fn local_received_ignores_option() {
    let t = two("fl-local").await;
    let c = asked(&t).await;
    let mine = mirror(&t, &c.uuid);
    assert!(!agents::by_id(&common::db(&t.b), t.agent).unwrap().unwrap().browse);
    assert_eq!(names(&t.b.chat.conv_files(mine.id, "").await.unwrap()), ["src", "README.md"]);
    let f = t.b.chat.conv_file(mine.id, "src/main.rs").await.unwrap();
    assert_eq!(f.bytes, b"fn main() {}\n");
    assert_eq!(code(t.b.chat.conv_file(mine.id, ".env").await), "files_denied");
}

/// 받는 쪽 조건 — 보낸 대화 uuid · 공유 사본 · 나간 대화는 files_off, 미페어링은 not_paired, 잘못된 uuid 는 invalid.
#[tokio::test(flavor = "multi_thread")]
async fn remote_refusals() {
    let t = two("fl-refuse").await;
    let c = asked(&t).await;
    agents::set_browse(&common::db(&t.b), t.agent, true).unwrap();
    // B 가 A 에게 같은 uuid 로 물음 — A 쪽은 보낸 대화라 거절.
    let req = Request::Files { conv: c.uuid.clone(), agent: String::new(), path: String::new(), from: 0 };
    let (resp, _) = t.b.node.send(t.a.addr, None, &req).await.unwrap();
    assert_eq!(resp, Response::error("files_off"));
    // 페어링 안 된 C.
    let x = common::side("fl-refuse-c", Duration::ZERO).await;
    let (resp, _) = x.node.send(t.b.addr, None, &req).await.unwrap();
    assert_eq!(resp, Response::error("not_paired"));
    let read = Request::FileRead { conv: c.uuid.clone(), agent: String::new(), path: "README.md".into(), offset: 0, size: None, mtime: None };
    let (resp, _) = x.node.send(t.b.addr, None, &read).await.unwrap();
    assert_eq!(resp, Response::error("not_paired"));
    // 잘못된 uuid.
    let bad = Request::FileRead { conv: "x".into(), agent: String::new(), path: "README.md".into(), offset: 0, size: None, mtime: None };
    let (resp, _) = t.a.node.send(t.b.addr, None, &bad).await.unwrap();
    assert_eq!(resp, Response::error("invalid"));
    let long = Request::Files { conv: c.uuid.clone(), agent: String::new(), path: "a/".repeat(3000), from: 0 };
    let (resp, _) = t.a.node.send(t.b.addr, None, &long).await.unwrap();
    assert_eq!(resp, Response::error("invalid"));
    // 첫 조각(열람 기록)을 건너뛴 조각 — 앞 조각 크기 · 수정 시각 없이 offset > 0 은 거절.
    let skip = Request::FileRead { conv: c.uuid.clone(), agent: String::new(), path: "README.md".into(), offset: 1, size: None, mtime: None };
    let (resp, _) = t.a.node.send(t.b.addr, None, &skip).await.unwrap();
    assert_eq!(resp, Response::error("changed"));
    // 공유 사본(관람자 쪽) — 이 PC 화면도 묻지 않고 files_off.
    let copy = chat::open_conversation(&common::db(&t.a), "0123abcd-0000-4000-8000-000000000001", t.b_id, "review", Dir::Shared).unwrap();
    assert_eq!(code(t.a.chat.conv_files(copy.id, "").await), "files_off");
    assert_eq!(code(t.a.chat.conv_file(copy.id, "README.md").await), "files_off");
    // B 가 대화를 나가면 거절.
    let mine = mirror(&t, &c.uuid);
    t.b.chat.leave_conversation(mine.id).unwrap();
    assert_eq!(code(t.a.chat.conv_files(c.id, "").await), "files_off");
}

/// 이전 버전 상대(Pong 에 files 없음) — 묻지 않고 old_peer.
#[tokio::test(flavor = "multi_thread")]
async fn caps_old_peer_not_asked() {
    let t = two("fl-old").await;
    let c = asked(&t).await;
    agents::set_browse(&common::db(&t.b), t.agent, true).unwrap();
    let old = common::old_peer(
        Identity::load_or_create(&t.b.paths.identity_file()).unwrap(),
        serde_json::json!({"type": "pong", "focus": false, "ctx": true, "share": true, "leave": true, "clear": true}),
    )
    .await;
    common::db(&t.a).execute("UPDATE peers SET addr = ?1 WHERE id = ?2", (old.to_string(), t.b_id)).unwrap();
    assert_eq!(code(t.a.chat.conv_files(c.id, "").await), "old_peer");
    assert_eq!(code(t.a.chat.conv_file(c.id, "README.md").await), "old_peer");
}

/// Pong 깃발은 각자 자기 뜻 — 하나씩만 켠 상대 다섯에서 knows_* 가 그 하나만 참.
#[tokio::test(flavor = "multi_thread")]
async fn caps_flags_independent() {
    let t = two("fl-caps").await;
    let flags = ["ctx", "share", "leave", "clear", "files"];
    for on in flags {
        let mut pong = serde_json::json!({"type": "pong", "focus": false});
        pong[on] = serde_json::Value::Bool(true);
        let old = common::old_peer(Identity::load_or_create(&t.b.paths.identity_file()).unwrap(), pong).await;
        common::db(&t.a).execute("UPDATE peers SET addr = ?1 WHERE id = ?2", (old.to_string(), t.b_id)).unwrap();
        let n = &t.a.node;
        let got = [
            n.knows_context(t.b_id).await.unwrap(),
            n.knows_share(t.b_id).await.unwrap(),
            n.knows_leave(t.b_id).await.unwrap(),
            n.knows_clear(t.b_id).await.unwrap(),
            n.knows_files(t.b_id).await.unwrap(),
        ];
        let want: Vec<bool> = flags.iter().map(|f| *f == on).collect();
        assert_eq!(got.to_vec(), want, "{on} 만 켬");
    }
    // 지금 버전은 모두 안다.
    common::db(&t.a).execute("UPDATE peers SET addr = ?1 WHERE id = ?2", (t.b.addr.to_string(), t.b_id)).unwrap();
    let c = t.a.node.caps(t.b_id).await.unwrap();
    assert!(c.ctx && c.share && c.leave && c.clear && c.files);
}

/// 정확히 1 MiB(조각 32개) 파일도 끝까지 · 여러 파일을 한꺼번에 열어도(상대 IP 당 동시 연결 한도 4) 모두 받는다.
#[tokio::test(flavor = "multi_thread")]
async fn remote_max_file_and_parallel_opens() {
    let t = two("fl-par").await;
    let c = asked(&t).await;
    agents::set_browse(&common::db(&t.b), t.agent, true).unwrap();
    let full: Vec<u8> = (0..MAX_FILE as usize).map(|i| b'a' + (i % 26) as u8).collect();
    std::fs::write(t.work.join("full.txt"), &full).unwrap();
    let f = t.a.chat.conv_file(c.id, "full.txt").await.unwrap();
    assert_eq!((f.size, f.bytes == full), (MAX_FILE, true));
    for i in 0..6 {
        std::fs::write(t.work.join(format!("p{i}.txt")), vec![b'0' + i as u8; CHUNK * 3]).unwrap();
    }
    let opens = (0..6).map(|i| {
        let chat = t.a.chat.clone();
        let id = c.id;
        tokio::spawn(async move { chat.conv_file(id, &format!("p{i}.txt")).await.map(|f| f.bytes.len()) })
    });
    let lists = (0..4).map(|_| {
        let chat = t.a.chat.clone();
        let id = c.id;
        tokio::spawn(async move { chat.conv_files(id, "").await.map(|l| l.entries.len()) })
    });
    for h in opens {
        assert_eq!(h.await.unwrap().map_err(|e| e.code()), Ok(CHUNK * 3));
    }
    for h in lists {
        assert!(h.await.unwrap().map_err(|e| e.code()).is_ok());
    }
}

/// 세션 생성 뒤 첫 글 전(상대 PC 에 대화가 아직 없음) — 허용한 에이전트 폴더가 보인다.
#[tokio::test(flavor = "multi_thread")]
async fn session_before_first_message() {
    let t = two("fl-sess").await;
    let c = t.a.chat.open_session(t.b_id, "review", None, an_agent::chat::Compose::default()).unwrap();
    assert_eq!(code(t.a.chat.conv_files(c.id, "").await), "files_off", "허용 끔이면 대화가 없어도 거절");
    agents::set_browse(&common::db(&t.b), t.agent, true).unwrap();
    assert_eq!(names(&t.a.chat.conv_files(c.id, "").await.unwrap()), ["src", "README.md"]);
    let f = t.a.chat.conv_file(c.id, "README.md").await.unwrap();
    assert_eq!(String::from_utf8(f.bytes).unwrap(), "# 안녕
");
    assert!(chat::list(&common::db(&t.b)).unwrap().iter().all(|x| x.uuid != c.uuid), "폴더 보기가 상대에 대화를 만들지 않는다");
    // 없는 에이전트 이름 · 빈 이름 — 거절.
    let fake = Request::Files { conv: "0123abcd-0000-4000-8000-0000000000bb".into(), agent: "nobody".into(), path: String::new(), from: 0 };
    assert_eq!(t.a.node.send(t.b.addr, None, &fake).await.unwrap().0, Response::error("files_off"));
    let blank = Request::Files { conv: "0123abcd-0000-4000-8000-0000000000bc".into(), agent: " ".into(), path: String::new(), from: 0 };
    assert_eq!(t.a.node.send(t.b.addr, None, &blank).await.unwrap().0, Response::error("files_off"));
    let long = Request::Files { conv: "0123abcd-0000-4000-8000-0000000000bd".into(), agent: "x".repeat(257), path: String::new(), from: 0 };
    assert_eq!(t.a.node.send(t.b.addr, None, &long).await.unwrap().0, Response::error("invalid"));
}

/// 대화가 있으면 요청한 이름이 아니라 대화의 에이전트를 따른다 · 나간 대화(묘비)는 요청 이름이 있어도 거절.
#[tokio::test(flavor = "multi_thread")]
async fn session_conv_agent_wins_and_left_refused() {
    let t = two("fl-wins").await;
    let c = asked(&t).await;
    let other = std::env::temp_dir().join(format!("an-agent-files-other-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&other);
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("other.txt"), "o").unwrap();
    let o = agents::add(&common::db(&t.b), "other", &other.to_string_lossy(), "").unwrap();
    agents::set_browse(&common::db(&t.b), o.id, true).unwrap();
    // review(대화 에이전트)는 끔, other 는 켬 — 대화가 있으니 other 이름으로 물어도 거절.
    let req = Request::Files { conv: c.uuid.clone(), agent: "other".into(), path: String::new(), from: 0 };
    assert_eq!(t.a.node.send(t.b.addr, None, &req).await.unwrap().0, Response::error("files_off"));
    // 대화가 없는 uuid 로 other 를 부르면 그 에이전트 폴더(허용했으므로).
    let fresh = Request::Files { conv: "0123abcd-0000-4000-8000-0000000000be".into(), agent: "other".into(), path: String::new(), from: 0 };
    match t.a.node.send(t.b.addr, None, &fresh).await.unwrap().0 {
        Response::Files { entries, .. } => assert_eq!(entries.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["other.txt"]),
        r => panic!("{r:?}"),
    }
    // B 가 대화를 나가면(묘비) 그 uuid 로는 요청 이름이 있어도 거절.
    let mine = mirror(&t, &c.uuid);
    t.b.chat.leave_conversation(mine.id).unwrap();
    let after = Request::Files { conv: c.uuid.clone(), agent: "other".into(), path: String::new(), from: 0 };
    let (resp, _) = t.a.node.send(t.b.addr, None, &after).await.unwrap();
    assert!(matches!(resp, Response::Error { ref code } if code == "left" || code == "files_off"), "{resp:?}");
}
