//! 레일 폭 설정 · 필터 색 · 대화 글자색 · 페어링 해제 상대 기록 지우기 API.
mod common;
use an_agent::chat::{Chat, Run};
use an_agent::runner::RunOutput;
use an_app::notify::{self, Notifier};
use an_app::{chat_api, server};
use an_core::chat::{self as core_chat, Dir, State};
use an_core::{db, paths::Paths, peers};
use an_net::identity::Identity;
use an_net::node::{Me, Node};
use serde_json::{Value, json};
use std::sync::Arc;

fn idle() -> Run {
    Arc::new(|_| {
        Ok(RunOutput {
            text: "답".into(),
            session: "s".into(),
            is_error: false,
            turns: None,
            duration_ms: None,
            ctx_tokens: None,
        })
    })
}

struct Ui {
    port: u16,
    h: Vec<(&'static str, String)>,
    paths: Paths,
}

/// 운영과 같은 `router_with` 에 설정(`notify::routes`) · 대화(`chat_api::routes`)를 함께 붙인다.
async fn ui(tag: &str) -> Ui {
    let root = std::env::temp_dir().join(format!("an-app-um-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let node = Node::new(
        Identity::load_or_create(&paths.identity_file()).unwrap(),
        db::open(&paths.db_file()).unwrap(),
        Me { name: format!("u-{tag}"), host: format!("PC-{tag}"), port: listener.local_addr().unwrap().port() },
    );
    let chat = Chat::new(db::open(&paths.db_file()).unwrap(), node.clone(), idle());
    chat.attach();
    tokio::spawn(node.clone().serve(listener));
    let n = Notifier::new(db::open(&paths.db_file()).unwrap(), |_| {}).unwrap();
    let web = server::bind().await.unwrap();
    let port = web.local_addr().unwrap().port();
    let token = server::new_token();
    let status = server::Status { version: "t".into(), data_dir: "d".into(), db: "ok".into() };
    let app = server::router_with(port, token.clone(), status, || Ok(()), notify::routes(n).merge(chat_api::routes(chat)));
    tokio::spawn(async move { axum::serve(web, app).await.unwrap() });
    let h = vec![
        common::host(port),
        common::origin(port),
        ("Authorization", format!("Bearer {token}")),
        ("Content-Type", "application/json".to_string()),
    ];
    Ui { port, h, paths }
}

impl Ui {
    async fn call(&self, method: &str, path: &str, body: Value) -> (u16, Value) {
        let text = if body.is_null() { String::new() } else { body.to_string() };
        let (code, raw) = common::send_body(self.port, method, path, &self.h, &text).await;
        (code, serde_json::from_str(raw.split("\r\n\r\n").nth(1).unwrap_or("")).unwrap_or(Value::Null))
    }
    fn db(&self) -> db::Connection {
        db::open(&self.paths.db_file()).unwrap()
    }
}

/// `ui_rail_width` — 64 · 360 받음 · 63 · 361 400(값 그대로), 읽으면 저장한 값, 처음엔 null.
#[tokio::test(flavor = "multi_thread")]
async fn rail_width_setting() {
    let u = ui("rw").await;
    let (_, s) = u.call("GET", "/api/settings", Value::Null).await;
    assert_eq!(s["ui_rail_width"], Value::Null, "처음 = 저장 안 함");
    for w in [64, 360, 200] {
        let (code, s) = u.call("PUT", "/api/settings", json!({ "ui_rail_width": w, "ui_tile_size": "small" })).await;
        assert_eq!((code, &s["ui_rail_width"]), (200, &json!(w)), "{s}");
    }
    for bad in [63, 361] {
        let (code, _) = u.call("PUT", "/api/settings", json!({ "ui_rail_width": bad })).await;
        assert_eq!(code, 400, "{bad}");
    }
    let (_, s) = u.call("GET", "/api/settings", Value::Null).await;
    assert_eq!((&s["ui_rail_width"], &s["ui_tile_size"]), (&json!(200), &json!("small")));
}

/// 필터 PATCH `color` — 일곱 색 받음 · 그 밖 400, 만들면 흰색, 목록에 색.
#[tokio::test(flavor = "multi_thread")]
async fn filter_color() {
    let u = ui("fc").await;
    let (code, f) = u.call("POST", "/api/rail-folders", json!({ "name": "서버" })).await;
    assert_eq!((code, &f["color"]), (201, &json!("white")), "{f}");
    let path = format!("/api/rail-folders/{}", f["id"]);
    for c in an_core::agents::ICON_COLORS {
        let (code, r) = u.call("PATCH", &path, json!({ "color": c })).await;
        assert_eq!((code, &r["color"], &r["name"]), (200, &json!(c), &json!("서버")), "{r}");
    }
    for bad in ["red", "", " white"] {
        let (code, _) = u.call("PATCH", &path, json!({ "color": bad })).await;
        assert_eq!(code, 400, "{bad:?}");
    }
    let (_, list) = u.call("GET", "/api/rail-folders", Value::Null).await;
    assert_eq!(list[0]["color"], json!("white"), "마지막 받은 색");
    // 연필 상자는 이름을 늘 함께 보낸다 — 같은 이름 + 색은 409 가 아니다.
    let (code, r) = u.call("PATCH", &path, json!({ "name": "서버", "color": "peer-2" })).await;
    assert_eq!((code, &r["name"], &r["color"]), (200, &json!("서버"), &json!("peer-2")), "{r}");
    let (code, r) = u.call("POST", "/api/rail-folders", json!({ "name": "서버" })).await;
    assert_eq!((code, &r["error"]), (409, &json!("같은 이름의 필터가 있습니다")));
}

/// 대화 PATCH `title_color` — 받음 · 지움(빈 값) · 틀린 값(흰색 포함) 400, title · starred 키는 그대로, 목록에 보인다.
#[tokio::test(flavor = "multi_thread")]
async fn conversation_title_color() {
    let u = ui("tc").await;
    let id = {
        let c = u.db();
        let p = peers::upsert(&c, b"k", "상대", "h", "127.0.0.1:1", "r").unwrap().id;
        core_chat::open_conversation(&c, "u1", p, "a", Dir::Out).unwrap().id
    };
    let path = format!("/api/conversations/{id}");
    let (code, r) = u.call("PATCH", &path, json!({ "title_color": "peer-3" })).await;
    assert_eq!((code, &r["title_color"], &r["title"], &r["starred"]), (200, &json!("peer-3"), &Value::Null, &json!(false)), "{r}");
    let (_, list) = u.call("GET", "/api/conversations", Value::Null).await;
    assert_eq!(list[0]["title_color"], json!("peer-3"), "{list}");
    let (code, r) = u.call("PATCH", &path, json!({ "starred": true })).await;
    assert_eq!((code, &r["title_color"], &r["starred"]), (200, &json!("peer-3"), &json!(true)), "준 항목만");
    let (code, r) = u.call("PATCH", &path, json!({ "title_color": "" })).await;
    assert_eq!((code, &r["title_color"]), (200, &Value::Null));
    for bad in ["white", "red"] {
        let (code, _) = u.call("PATCH", &path, json!({ "title_color": bad })).await;
        assert_eq!(code, 400, "{bad}");
    }
}

/// 페어링 해제 상대 기록 지우기 — 페어링된 상대 409(대화 그대로), 해제 뒤 204 · 그 상대 대화 · 글 사라짐 · 다른 상대 대화는 남음.
#[tokio::test(flavor = "multi_thread")]
async fn forget_unpaired_peer() {
    let u = ui("fg").await;
    let (gone, keep) = {
        let c = u.db();
        let gone = peers::upsert(&c, b"k1", "옛 상대", "h", "127.0.0.1:1", "r").unwrap().id;
        let keep = peers::upsert(&c, b"k2", "상대", "h", "127.0.0.1:2", "r").unwrap().id;
        for (uuid, p) in [("g1", gone), ("g2", gone), ("k1", keep)] {
            let conv = core_chat::open_conversation(&c, uuid, p, "a", Dir::Out).unwrap();
            core_chat::add_human(&c, conv.id, &format!("m-{uuid}"), "글", State::Done, true, false).unwrap();
        }
        (gone, keep)
    };
    let path = format!("/api/peers/{gone}/forget");
    let (code, r) = u.call("POST", &path, Value::Null).await;
    assert_eq!(code, 409, "페어링된 상대는 거절 {r}");
    assert_eq!(core_chat::list(&u.db()).unwrap().len(), 3, "거절이면 그대로");
    assert!(peers::remove(&u.db(), gone).unwrap());
    let (code, _) = u.call("POST", &path, Value::Null).await;
    assert_eq!(code, 204);
    let left: Vec<i64> = core_chat::list(&u.db()).unwrap().into_iter().map(|c| c.peer_id).collect();
    assert_eq!(left, [keep]);
    let (_, list) = u.call("GET", "/api/conversations", Value::Null).await;
    assert_eq!(list.as_array().unwrap().len(), 1, "{list}");
    let (code, _) = u.call("POST", &path, Value::Null).await;
    assert_eq!(code, 204, "다시 불러도 지울 것이 없을 뿐");
}

/// 해제 상대 기록 지우기 — 그 상대 대화에 도는 실행이 있으면 409(그대로), 다른 상대(관람자)에게 공유한 대화면 관람자에게 공유 끝(`ShareEnd`)을 남긴다.
#[tokio::test(flavor = "multi_thread")]
async fn forget_unpaired_running_and_watchers() {
    let u = ui("fw").await;
    let (gone, watcher, busy) = {
        let c = u.db();
        let gone = peers::upsert(&c, b"k1", "옛 상대", "h", "127.0.0.1:1", "r").unwrap().id;
        let watcher = peers::upsert(&c, b"k2", "관람자", "h", "127.0.0.1:2", "r").unwrap().id;
        let shared = core_chat::open_conversation(&c, "s1", gone, "a", Dir::Out).unwrap();
        assert!(an_core::share::add(&c, shared.id, watcher).unwrap());
        let busy = core_chat::open_conversation(&c, "b1", gone, "a", Dir::In).unwrap();
        core_chat::add_human(&c, busy.id, "m-b1", "글", State::Running, false, true).unwrap();
        assert!(peers::remove(&c, gone).unwrap());
        (gone, watcher, busy.id)
    };
    let path = format!("/api/peers/{gone}/forget");
    let (code, r) = u.call("POST", &path, Value::Null).await;
    assert_eq!(code, 409, "실행 중 {r}");
    assert_eq!(core_chat::list(&u.db()).unwrap().len(), 2, "거절이면 그대로");
    u.db().execute("UPDATE messages SET state = 'done' WHERE conversation_id = ?1", [busy]).unwrap();
    let (code, _) = u.call("POST", &path, Value::Null).await;
    assert_eq!(code, 204);
    let c = u.db();
    assert!(core_chat::list(&c).unwrap().is_empty());
    let n = |sql: &str| c.query_row(sql, [watcher], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!(n("SELECT count(*) FROM shares WHERE peer_id = ?1"), 0);
    assert_eq!(
        n("SELECT count(*) FROM outbox WHERE peer_id = ?1 AND json_extract(frame, '$.type') = 'share_end'"),
        1,
        "관람자 사본이 끝난다"
    );
}

/// 대화 메모 API — GET 없음 = null · PUT 쓰기 · 공백뿐 = 지움 · 4001자 400 · 없는 대화 404. 대화 목록 JSON 에는 싣지 않는다(이 PC 의 기록 — 세부정보만 읽는다).
#[tokio::test(flavor = "multi_thread")]
async fn conversation_memo_api() {
    let u = ui("memo").await;
    let id = {
        let c = u.db();
        let pe = peers::upsert(&c, b"k1", "상대", "h", "127.0.0.1:1", "r").unwrap().id;
        core_chat::open_conversation(&c, "m1", pe, "a", Dir::Out).unwrap().id
    };
    let path = format!("/api/conversations/{id}/memo");
    let (code, r) = u.call("GET", &path, Value::Null).await;
    assert_eq!((code, &r["memo"]), (200, &Value::Null));
    let (code, r) = u.call("PUT", &path, json!({ "memo": "배포는 금요일" })).await;
    assert_eq!((code, &r["memo"]), (200, &json!("배포는 금요일")), "{r}");
    let (_, r) = u.call("GET", &path, Value::Null).await;
    assert_eq!(r["memo"], json!("배포는 금요일"));
    let (_, list) = u.call("GET", "/api/conversations", Value::Null).await;
    assert!(list[0].get("memo").is_none(), "목록에 싣지 않음");
    let (code, _) = u.call("PUT", &path, json!({ "memo": "가".repeat(4001) })).await;
    assert_eq!(code, 400);
    let (_, r) = u.call("GET", &path, Value::Null).await;
    assert_eq!(r["memo"], json!("배포는 금요일"), "거절이면 그대로");
    let (code, r) = u.call("PUT", &path, json!({ "memo": "  " })).await;
    assert_eq!((code, &r["memo"]), (200, &Value::Null));
    let (code, _) = u.call("GET", "/api/conversations/999/memo", Value::Null).await;
    assert_eq!(code, 404);
    let (code, _) = u.call("PUT", "/api/conversations/999/memo", json!({ "memo": "x" })).await;
    assert_eq!(code, 404);
}
