mod common;
use an_agent::chat::{Chat, Run};
use an_agent::runner::{RunInput, RunOutput, Session};
use an_app::{chat_api, server};
use an_core::{db, paths::Paths};
use an_net::identity::Identity;
use an_net::node::{Me, Node};
use std::sync::Arc;

/// 실행기 대역 — `claude -p` 대신 "답: {입력}".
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
            turns: Some(2),
            duration_ms: Some(1500),
            ctx_tokens: None,
        })
    })
}

#[allow(dead_code)] // 같은 모양의 다른 시험 파일과 맞춘 대역 — 이 파일은 chat · paths 만 쓴다
struct Side {
    node: Arc<Node>,
    chat: Arc<Chat>,
    addr: std::net::SocketAddr,
    paths: Paths,
}

async fn side(tag: &str) -> Side {
    let root = std::env::temp_dir().join(format!("an-app-rf-{tag}-{}", std::process::id()));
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
    Side {
        node,
        chat,
        addr,
        paths,
    }
}

/// 운영과 같은 `router_with` + `chat_api::routes`. 돌려주는 값: 요청에 붙일 헤더(Host · Origin · 쿠키 · JSON).
async fn web(chat: Arc<Chat>) -> (u16, Vec<(&'static str, String)>) {
    let listener = server::bind().await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let token = server::new_token();
    let status = server::Status {
        version: "t".into(),
        data_dir: "d".into(),
        db: "ok".into(),
    };
    let app = server::router_with(
        port,
        token.clone(),
        status,
        || Ok(()),
        chat_api::routes(chat),
    );
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let headers = vec![
        common::host(port),
        common::origin(port),
        ("Authorization", format!("Bearer {token}")),
        ("Content-Type", "application/json".to_string()),
    ];
    (port, headers)
}

async fn call(
    port: u16,
    h: &[(&str, String)],
    method: &str,
    path: &str,
    body: &str,
) -> (u16, serde_json::Value) {
    let (code, raw) = common::send_body(port, method, path, h, body).await;
    let text = raw.split("\r\n\r\n").nth(1).unwrap_or("");
    (
        code,
        serde_json::from_str(text).unwrap_or(serde_json::Value::Null),
    )
}


fn peer_row(s: &Side, name: &str) -> i64 {
    let c = db::open(&s.paths.db_file()).unwrap();
    c.execute(
        "INSERT INTO peers (spki, name, host, addr, my_ok, their_ok, created_at) VALUES (?1, ?2, 'h', '127.0.0.1:1', 1, 1, 0)",
        (name.as_bytes(), name),
    )
    .unwrap();
    c.last_insert_rowid()
}

fn j(v: serde_json::Value) -> String {
    v.to_string()
}

/// 만들기 · 이름 규칙 · 같은 이름 · 이름 바꾸기 · 삭제 · 순서(PUT /api/order rail_folders).
#[tokio::test(flavor = "multi_thread")]
async fn folders_crud_and_order() {
    let a = side("crud").await;
    let (port, h) = web(a.chat.clone()).await;
    let (code, f1) = call(port, &h, "POST", "/api/rail-folders", &j(serde_json::json!({ "name": " 서버 작업 " }))).await;
    assert_eq!((code, f1["name"].as_str(), f1["open"].as_bool()), (201, Some("서버 작업"), Some(true)), "{f1}");
    let (code, r) = call(port, &h, "POST", "/api/rail-folders", &j(serde_json::json!({ "name": "서버 작업" }))).await;
    assert_eq!(code, 409, "같은 이름 {r}");
    for bad in ["", "   ", &"가".repeat(41)] {
        let (code, r) = call(port, &h, "POST", "/api/rail-folders", &j(serde_json::json!({ "name": bad }))).await;
        assert_eq!(code, 400, "{bad:?} {r}");
    }
    let (code, _) = call(port, &h, "POST", "/api/rail-folders", &j(serde_json::json!({ "name": "가".repeat(40) }))).await;
    assert_eq!(code, 201, "40자는 된다");
    let (_, f2) = call(port, &h, "POST", "/api/rail-folders", &j(serde_json::json!({ "name": "기획" }))).await;
    let p1 = format!("/api/rail-folders/{}", f1["id"]);
    let (code, r) = call(port, &h, "PATCH", &p1, &j(serde_json::json!({ "name": "기획" }))).await;
    assert_eq!(code, 409, "다른 폴더 이름 {r}");
    let (code, r) = call(port, &h, "PATCH", &p1, &j(serde_json::json!({ "name": "서버" }))).await;
    assert_eq!((code, r["name"].as_str()), (200, Some("서버")), "{r}");
    let (code, _) = call(port, &h, "PATCH", &p1, "{}").await;
    assert_eq!(code, 400);
    let (code, _) = call(port, &h, "PATCH", "/api/rail-folders/999", &j(serde_json::json!({ "open": false }))).await;
    assert_eq!(code, 404);
    let order = serde_json::json!({ "kind": "rail_folders", "ids": [f2["id"], f1["id"]] });
    let (code, r) = call(port, &h, "PUT", "/api/order", &j(order)).await;
    assert_eq!(code, 204, "{r}");
    let (_, list) = call(port, &h, "GET", "/api/rail-folders", "").await;
    assert_eq!(list[0]["id"], f2["id"], "{list}");
    let (code, _) = call(port, &h, "DELETE", &p1, "").await;
    assert_eq!(code, 204);
    let (code, _) = call(port, &h, "DELETE", &p1, "").await;
    assert_eq!(code, 404);
}

/// 넣기 · 옮기기 · 빼기 · '나' · 없는 타일 · 없는 폴더 거절, 폴더를 지우면 안 타일은 소속이 없어진다.
#[tokio::test(flavor = "multi_thread")]
async fn folders_place_items() {
    let a = side("place").await;
    let (port, h) = web(a.chat.clone()).await;
    let p = peer_row(&a, "p1");
    let (_, g) = call(port, &h, "POST", "/api/groups", &j(serde_json::json!({ "name": "그룹" }))).await;
    let (_, f) = call(port, &h, "POST", "/api/rail-folders", &j(serde_json::json!({ "name": "A" }))).await;
    let (_, f2) = call(port, &h, "POST", "/api/rail-folders", &j(serde_json::json!({ "name": "B" }))).await;
    let put = |kind: &str, id: serde_json::Value, folder: serde_json::Value| j(serde_json::json!({ "kind": kind, "id": id, "folder": folder }));
    let (code, r) = call(port, &h, "PUT", "/api/rail-folders/items", &put("peer", p.into(), f["id"].clone())).await;
    assert_eq!(code, 204, "{r}");
    let (code, _) = call(port, &h, "PUT", "/api/rail-folders/items", &put("group", g["id"].clone(), f["id"].clone())).await;
    assert_eq!(code, 204);
    let (_, list) = call(port, &h, "GET", "/api/rail-folders", "").await;
    assert_eq!(list[0]["items"], serde_json::json!([{ "kind": "group", "id": g["id"] }, { "kind": "peer", "id": p }]), "{list}");
    let (code, _) = call(port, &h, "PUT", "/api/rail-folders/items", &put("peer", p.into(), f2["id"].clone())).await;
    assert_eq!(code, 204, "다른 폴더로 옮김");
    let (_, list) = call(port, &h, "GET", "/api/rail-folders", "").await;
    assert_eq!((list[0]["items"].as_array().unwrap().len(), list[1]["items"].as_array().unwrap().len()), (1, 1), "{list}");
    let (code, _) = call(port, &h, "PUT", "/api/rail-folders/items", &put("peer", p.into(), serde_json::Value::Null)).await;
    assert_eq!(code, 204, "빼기");
    for (kind, id, folder, why) in [
        ("me", serde_json::json!(0), f["id"].clone(), "'나'"),
        ("peer", serde_json::json!(999), f["id"].clone(), "없는 상대"),
        ("group", serde_json::json!(999), f["id"].clone(), "없는 그룹"),
        ("peer", serde_json::json!(p), serde_json::json!(999), "없는 폴더"),
    ] {
        let (code, r) = call(port, &h, "PUT", "/api/rail-folders/items", &put(kind, id, folder)).await;
        assert_eq!(code, 400, "{why} {r}");
    }
    let (code, _) = call(port, &h, "DELETE", &format!("/api/groups/{}", g["id"]), "").await;
    assert_eq!(code, 204);
    let (_, list) = call(port, &h, "GET", "/api/rail-folders", "").await;
    assert_eq!(list[0]["items"], serde_json::json!([]), "그룹을 지우면 소속만 빠짐 {list}");
}

/// 펼침 저장 — 다시 읽어도 그대로(다시 열기 = 새 요청).
#[tokio::test(flavor = "multi_thread")]
async fn open_state_persists() {
    let a = side("open").await;
    let (port, h) = web(a.chat.clone()).await;
    let (_, f) = call(port, &h, "POST", "/api/rail-folders", &j(serde_json::json!({ "name": "A" }))).await;
    let path = format!("/api/rail-folders/{}", f["id"]);
    let (code, r) = call(port, &h, "PATCH", &path, &j(serde_json::json!({ "open": false }))).await;
    assert_eq!((code, r["open"].as_bool()), (200, Some(false)), "{r}");
    let (port2, h2) = web(a.chat.clone()).await;
    let (_, list) = call(port2, &h2, "GET", "/api/rail-folders", "").await;
    assert_eq!(list[0]["open"].as_bool(), Some(false), "새 서버(다시 열기)에서도 접힘 {list}");
    let (_, r) = call(port, &h, "PATCH", &path, &j(serde_json::json!({ "open": true }))).await;
    assert_eq!(r["open"].as_bool(), Some(true));
}
