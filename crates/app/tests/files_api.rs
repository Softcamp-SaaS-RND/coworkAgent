mod common;
use an_agent::chat::{Chat, Run};
use an_agent::runner::{RunInput, RunOutput, Session};
use an_app::notify::{self, Notifier};
use an_app::{chat_api, peers_api, server};
use an_core::{agents, chat, db, paths::Paths};
use an_net::identity::Identity;
use an_net::node::{Me, Node, PAIRING_WINDOW};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn echo() -> Run {
    Arc::new(|input: RunInput| {
        let session = match &input.session {
            Session::New(id) | Session::Resume(id) => id.clone(),
        };
        Ok(RunOutput {
            text: format!(
                "답: {}",
                // 실행 입력의 원격 본문(`<원격 본문>` 구분자 안)만 되돌린다.
                input
                    .text
                    .rsplit_once("<원격 본문>\n")
                    .and_then(|(_, r)| r.strip_suffix("\n</원격 본문>"))
                    .unwrap_or(&input.text)
            ),
            session,
            is_error: false,
            turns: Some(1),
            duration_ms: Some(10),
            ctx_tokens: None,
        })
    })
}

struct Side {
    node: Arc<Node>,
    addr: std::net::SocketAddr,
    paths: Paths,
    port: u16,
    h: Vec<(&'static str, String)>,
}

/// 노드 · 대화 · 운영과 같은 로컬 API(피어 · 설정 · 대화) 한 벌.
async fn side(tag: &str) -> Side {
    let root = std::env::temp_dir().join(format!("an-app-files-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .unwrap();
    let addr = listener.local_addr().unwrap();
    let node = Node::new(
        Identity::load_or_create(&paths.identity_file()).unwrap(),
        db::open(&paths.db_file()).unwrap(),
        Me {
            name: format!("user-{tag}"),
            host: format!("PC-{tag}"),
            port: addr.port(),
        },
    );
    let chat = Chat::new(db::open(&paths.db_file()).unwrap(), node.clone(), echo());
    chat.attach();
    tokio::spawn(node.clone().serve(listener));
    let (port, h) = web(&paths, node.clone(), chat.clone()).await;
    Side {
        node,
        addr,
        paths,
        port,
        h,
    }
}

async fn web(
    paths: &Paths,
    node: Arc<Node>,
    chat: Arc<Chat>,
) -> (u16, Vec<(&'static str, String)>) {
    let listener = server::bind().await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let token = server::new_token();
    let status = server::Status {
        version: "t".into(),
        data_dir: "d".into(),
        db: "ok".into(),
    };
    let notifier = Notifier::new(db::open(&paths.db_file()).unwrap(), |_| {}).unwrap();
    let app = server::router_with(
        port,
        token.clone(),
        status,
        || Ok(()),
        peers_api::routes(node)
            .merge(notify::routes(notifier))
            .merge(chat_api::routes(chat)),
    );
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let h = vec![
        common::host(port),
        common::origin(port),
        ("Authorization", format!("Bearer {token}")),
        ("Content-Type", "application/json".to_string()),
    ];
    (port, h)
}

impl Side {
    async fn call(&self, method: &str, path: &str, body: Value) -> (u16, Value) {
        let body = if body.is_null() {
            String::new()
        } else {
            body.to_string()
        };
        let (code, raw) = common::send_body(self.port, method, path, &self.h, &body).await;
        let text = raw.split("\r\n\r\n").nth(1).unwrap_or("");
        (code, serde_json::from_str(text).unwrap_or(Value::Null))
    }

    fn db(&self) -> db::Connection {
        db::open(&self.paths.db_file()).unwrap()
    }
}

/// a 와 b 를 페어링 — (a 쪽 b 의 id, b 쪽 a 의 id).
async fn pair(a: &Side, b: &Side) -> (i64, i64) {
    let code = b.node.open_window(PAIRING_WINDOW);
    let pb = a.node.add(b.addr, Some(code)).await.unwrap();
    a.node.approve(pb.id).await.unwrap();
    let pa = b.node.peers().unwrap().remove(0);
    assert!(pa.paired());
    (pb.id, pa.id)
}

/// 대화 `conv` 의 글이 `n` 개가 될 때까지(최대 5초).
async fn wait_messages(s: &Side, conv: i64, n: usize) {
    let until = Instant::now() + Duration::from_secs(5);
    while chat::messages(&s.db(), conv).unwrap().len() < n {
        assert!(Instant::now() < until, "글 {n} 개를 기다렸다");
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
}

/// 새 대화로 묻고 답까지 기다린다 — 대화 id.
async fn ask(from: &Side, peer: i64, text: &str) -> i64 {
    let (code, r) = from
        .call(
            "POST",
            "/api/conversations",
            json!({ "peer_id": peer, "agent": "review", "text": text }),
        )
        .await;
    assert_eq!(code, 201, "{r}");
    let conv = r["conversation"]["id"].as_i64().unwrap();
    wait_messages(from, conv, 2).await;
    conv
}



/// B 의 에이전트 review 작업 폴더(README · 그림 비슷한 바이너리 · Latin-1 · BOM).
fn work(tag: &str) -> PathBuf {
    let w = std::env::temp_dir().join(format!("an-app-files-work-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&w);
    std::fs::create_dir_all(w.join("docs")).unwrap();
    std::fs::write(w.join("README.md"), "# 제목\n본문\n").unwrap();
    std::fs::write(w.join("bom.txt"), b"\xEF\xBB\xBFhello").unwrap();
    std::fs::write(w.join("logo.png"), b"\x89PNG\r\n\x1a\n\x00\x00").unwrap();
    std::fs::write(w.join("latin1.txt"), b"caf\xe9").unwrap();
    std::fs::write(w.join("docs/a.md"), "a").unwrap();
    w
}

fn q(path: &str) -> String {
    path.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-_.~/".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

async fn files(s: &Side, conv: i64, path: &str) -> (u16, Value) {
    s.call("GET", &format!("/api/conversations/{conv}/files?path={}", q(path)), Value::Null).await
}

async fn file(s: &Side, conv: i64, path: &str) -> (u16, Value) {
    s.call("GET", &format!("/api/conversations/{conv}/file?path={}", q(path)), Value::Null).await
}

/// 받은 대화(B 쪽) — 옵션과 무관하게 바로, 텍스트만 · 바이너리 · UTF-8 아님은 binary.
#[tokio::test(flavor = "multi_thread")]
async fn local_received_text_and_binary() {
    let (a, b) = (side("loc-a").await, side("loc-b").await);
    let (pb, _) = pair(&a, &b).await;
    let w = work("loc");
    agents::add(&b.db(), "review", &w.to_string_lossy(), "").unwrap();
    let conv_a = ask(&a, pb, "질문").await;
    let uuid = chat::by_id(&a.db(), conv_a).unwrap().unwrap().uuid;
    let conv_b = chat::list(&b.db()).unwrap().into_iter().find(|c| c.uuid == uuid).unwrap().id;
    let (code, l) = files(&b, conv_b, "").await;
    assert_eq!(code, 200, "{l}");
    let names: Vec<&str> = l["entries"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["docs", "bom.txt", "latin1.txt", "logo.png", "README.md"]);
    assert_eq!((l["entries"][0]["dir"].as_bool(), l["more"].as_bool()), (Some(true), Some(false)));
    let (code, f) = file(&b, conv_b, "README.md").await;
    assert_eq!((code, f["text"].as_str(), f["size"].as_u64()), (200, Some("# 제목\n본문\n"), Some(16)), "{f}");
    let (code, f) = file(&b, conv_b, "bom.txt").await;
    assert_eq!((code, f["text"].as_str()), (200, Some("hello")), "BOM 은 뺀다 {f}");
    for bin in ["logo.png", "latin1.txt"] {
        let (code, f) = file(&b, conv_b, bin).await;
        assert_eq!((code, f["error"].as_str()), (422, Some("binary")), "{bin} {f}");
    }
    let (code, f) = file(&b, conv_b, "../x").await;
    assert_eq!((code, f["error"].as_str()), (404, Some("files_denied")), "{f}");
    let (code, f) = file(&b, conv_b, "docs").await;
    assert_eq!((code, f["error"].as_str()), (404, Some("files_denied")), "폴더 {f}");
    let (code, f) = files(&b, 999_999, "").await;
    assert_eq!((code, f["error"].as_str()), (403, Some("files_off")), "없는 대화 {f}");
}

/// 보낸 대화(A 쪽) — B 가 허용하면 상대 PC 폴더, 허용 끔은 403 files_off, 1 MiB 넘음은 422 too_large.
#[tokio::test(flavor = "multi_thread")]
async fn remote_sent_follows_owner_option() {
    let (a, b) = (side("rem-a").await, side("rem-b").await);
    let (pb, _) = pair(&a, &b).await;
    let w = work("rem");
    let agent = agents::add(&b.db(), "review", &w.to_string_lossy(), "").unwrap();
    let conv = ask(&a, pb, "질문").await;
    let (code, r) = files(&a, conv, "").await;
    assert_eq!((code, r["error"].as_str()), (403, Some("files_off")), "{r}");
    let (code, r) = b.call("PATCH", &format!("/api/agents/{}", agent.id), json!({ "browse": true })).await;
    assert_eq!(code, 200, "{r}");
    let (code, l) = files(&a, conv, "docs").await;
    assert_eq!((code, l["entries"][0]["name"].as_str()), (200, Some("a.md")), "{l}");
    let (code, f) = file(&a, conv, "README.md").await;
    assert_eq!((code, f["text"].as_str()), (200, Some("# 제목\n본문\n")), "{f}");
    let (code, f) = file(&a, conv, "logo.png").await;
    assert_eq!((code, f["error"].as_str()), (422, Some("binary")), "{f}");
    std::fs::write(w.join("huge.log"), vec![b'x'; an_core::browse::MAX_FILE as usize + 1]).unwrap();
    let (code, f) = file(&a, conv, "huge.log").await;
    assert_eq!((code, f["error"].as_str()), (422, Some("too_large")), "{f}");
}

/// 이전 버전 상대 대역 — Ping 에는 files 없는 Pong, 그 밖 프레임은 읽고 끊는다(모르는 종류). 받은 요청 종류를 센다.
async fn old_peer(id: Identity, seen: Arc<std::sync::Mutex<Vec<String>>>) -> std::net::SocketAddr {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let addr = listener.local_addr().unwrap();
    let acceptor = tokio_rustls::TlsAcceptor::from(an_net::tls::server_config(&id));
    tokio::spawn(async move {
        loop {
            let Ok((tcp, _)) = listener.accept().await else { return };
            let (acceptor, seen) = (acceptor.clone(), seen.clone());
            tokio::spawn(async move {
                let Ok(mut s) = acceptor.accept(tcp).await else { return };
                let Ok(req) = an_net::proto::read_frame::<_, Value>(&mut s).await else { return };
                seen.lock().unwrap().push(req["type"].as_str().unwrap_or("").to_string());
                if req["type"] == "ping" {
                    let pong = json!({"type": "pong", "focus": false, "ctx": true, "share": true, "leave": true, "clear": true});
                    let _ = an_net::proto::write_frame(&mut s, &pong).await;
                }
            });
        }
    });
    addr
}

/// 이전 버전 상대 — 폴더 요청을 보내지 않고 409 old_peer.
#[tokio::test(flavor = "multi_thread")]
async fn old_peer_not_asked() {
    let (a, b) = (side("old-a").await, side("old-b").await);
    let (pb, _) = pair(&a, &b).await;
    let w = work("old");
    let agent = agents::add(&b.db(), "review", &w.to_string_lossy(), "").unwrap();
    agents::set_browse(&b.db(), agent.id, true).unwrap();
    let conv = ask(&a, pb, "질문").await;
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let old = old_peer(Identity::load_or_create(&b.paths.identity_file()).unwrap(), seen.clone()).await;
    a.db().execute("UPDATE peers SET addr = ?1 WHERE id = ?2", (old.to_string(), pb)).unwrap();
    let (code, r) = files(&a, conv, "").await;
    assert_eq!((code, r["error"].as_str()), (409, Some("old_peer")), "{r}");
    let (code, r) = file(&a, conv, "README.md").await;
    assert_eq!((code, r["error"].as_str()), (409, Some("old_peer")), "{r}");
    let kinds = seen.lock().unwrap().clone();
    assert!(kinds.iter().all(|k| k == "ping"), "폴더 요청을 보내지 않는다: {kinds:?}");
}

/// 거짓말하는 상대 대역 — Ping 에는 `files: true`, 폴더 요청에는 `answer(요청)` 를 돌려준다.
async fn lying_peer(id: Identity, answer: Arc<dyn Fn(&Value) -> Value + Send + Sync>, seen: Arc<std::sync::Mutex<usize>>) -> std::net::SocketAddr {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let addr = listener.local_addr().unwrap();
    let acceptor = tokio_rustls::TlsAcceptor::from(an_net::tls::server_config(&id));
    tokio::spawn(async move {
        loop {
            let Ok((tcp, _)) = listener.accept().await else { return };
            let (acceptor, answer, seen) = (acceptor.clone(), answer.clone(), seen.clone());
            tokio::spawn(async move {
                let Ok(mut s) = acceptor.accept(tcp).await else { return };
                let Ok(req) = an_net::proto::read_frame::<_, Value>(&mut s).await else { return };
                let resp = if req["type"] == "ping" {
                    json!({"type": "pong", "focus": false, "ctx": true, "share": true, "leave": true, "clear": true, "files": true})
                } else {
                    *seen.lock().unwrap() += 1;
                    answer(&req)
                };
                let _ = an_net::proto::write_frame(&mut s, &resp).await;
            });
        }
    });
    addr
}

fn b64(n: usize) -> String {
    an_net::proto::encode_chunk(&vec![b'x'; n])
}

type Answer = Arc<dyn Fn(&Value) -> Value + Send + Sync>;

/// 보는 쪽은 상대 값을 믿지 않는다 — 크기 상한 · 조각 수 · 위치 · 바뀐 수정 시각 · 큰 조각 · 깨진 base64 · 빈 페이지 반복 · 서식 문자 이름.
#[tokio::test(flavor = "multi_thread")]
async fn viewer_side_limits_against_lying_peer() {
    let (a, b) = (side("lie-a").await, side("lie-b").await);
    let (pb, _) = pair(&a, &b).await;
    let w = work("lie");
    let agent = agents::add(&b.db(), "review", &w.to_string_lossy(), "").unwrap();
    agents::set_browse(&b.db(), agent.id, true).unwrap();
    let conv = ask(&a, pb, "질문").await;
    let id = || Identity::load_or_create(&b.paths.identity_file()).unwrap();
    let max = an_core::browse::MAX_FILE;
    let chunk = an_core::browse::CHUNK;
    let cases: Vec<(&str, Answer, u16, &str)> = vec![
        ("크기 상한 넘음", Arc::new(move |_| json!({"type": "file_chunk", "size": max + 1, "mtime": 1, "offset": 0, "data": b64(10)})), 422, "too_large"),
        // 1 바이트씩 — 조각 수 상한(32)에서 멈춘다.
        ("조각 수 상한", Arc::new(move |r| json!({"type": "file_chunk", "size": max, "mtime": 1, "offset": r["offset"], "data": b64(1)})), 409, "changed"),
        ("위치가 다름", Arc::new(move |r| json!({"type": "file_chunk", "size": 100, "mtime": 1, "offset": r["offset"].as_u64().unwrap() + 5, "data": b64(10)})), 409, "changed"),
        ("수정 시각이 바뀜", Arc::new(move |r| json!({"type": "file_chunk", "size": 100, "mtime": r["offset"], "offset": r["offset"], "data": b64(10)})), 409, "changed"),
        ("크기보다 긴 조각", Arc::new(move |_| json!({"type": "file_chunk", "size": 5, "mtime": 1, "offset": 0, "data": b64(10)})), 409, "changed"),
        ("조각 상한 넘는 본문", Arc::new(move |_| json!({"type": "file_chunk", "size": max, "mtime": 1, "offset": 0, "data": b64(chunk + 1)})), 502, "retry"),
        ("깨진 base64", Arc::new(move |_| json!({"type": "file_chunk", "size": 4, "mtime": 1, "offset": 0, "data": "@@@@"})), 502, "retry"),
    ];
    for (what, answer, code, err) in cases {
        let seen = Arc::new(std::sync::Mutex::new(0));
        let fake = lying_peer(id(), answer, seen.clone()).await;
        a.db().execute("UPDATE peers SET addr = ?1 WHERE id = ?2", (fake.to_string(), pb)).unwrap();
        let (c, r) = file(&a, conv, "README.md").await;
        assert_eq!((c, r["error"].as_str()), (code, Some(err)), "{what} {r}");
        let n = *seen.lock().unwrap();
        assert!(n <= an_core::browse::MAX_CHUNKS, "{what}: 조각 요청 {n}");
    }
    // 빈 페이지에 next 를 다는 상대 — 한 번만 묻고 멈춘다.
    let seen = Arc::new(std::sync::Mutex::new(0));
    let fake = lying_peer(id(), Arc::new(|r| json!({"type": "files", "entries": [], "next": r["from"].as_u64().unwrap_or(0) + 1})), seen.clone()).await;
    a.db().execute("UPDATE peers SET addr = ?1 WHERE id = ?2", (fake.to_string(), pb)).unwrap();
    let (c, l) = files(&a, conv, "").await;
    assert_eq!((c, l["entries"].as_array().map(Vec::len)), (200, Some(0)), "{l}");
    assert_eq!(*seen.lock().unwrap(), 1, "빈 페이지 뒤 이어 묻지 않는다");
    // 서식 문자(방향 바꾸기) · 구분자 · 점 · 긴 이름은 버린다.
    let long = "가".repeat(256);
    let fake = lying_peer(
        id(),
        Arc::new(move |_| {
            json!({"type": "files", "entries": [
                {"name": "ok.txt", "dir": false, "size": 1},
                {"name": "evil\u{202E}txt.exe", "dir": false, "size": 1},
                {"name": "a/b", "dir": false, "size": 1},
                {"name": "..", "dir": true},
                {"name": long, "dir": false, "size": 1}
            ]})
        }),
        Arc::new(std::sync::Mutex::new(0)),
    )
    .await;
    a.db().execute("UPDATE peers SET addr = ?1 WHERE id = ?2", (fake.to_string(), pb)).unwrap();
    let (c, l) = files(&a, conv, "").await;
    let names: Vec<&str> = l["entries"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!((c, names), (200, vec!["ok.txt"]), "{l}");
}
