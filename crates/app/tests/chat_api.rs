mod common;
use an_agent::chat::{Chat, Run};
use an_agent::runner::{RunInput, RunOutput, Session};
use an_app::notify::Notifier;
use an_app::{chat_api, server};
use an_core::{agents, db, paths::Paths};
use an_net::identity::Identity;
use an_net::node::{Me, Node, PAIRING_WINDOW};
use std::sync::Arc;
use std::time::{Duration, Instant};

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

struct Side {
    node: Arc<Node>,
    chat: Arc<Chat>,
    addr: std::net::SocketAddr,
    paths: Paths,
}

async fn side(tag: &str) -> Side {
    let root = std::env::temp_dir().join(format!("an-app-chat-{tag}-{}", std::process::id()));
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

#[tokio::test(flavor = "multi_thread")]
async fn agents_crud_api() {
    let a = side("crud").await;
    let (port, h) = web(a.chat.clone()).await;
    let folder = a.paths.root().display().to_string();
    let body = serde_json::json!({ "name": "review", "folder": folder, "engine": "claude" }).to_string();
    let (code, made) = call(port, &h, "POST", "/api/agents", &body).await;
    assert_eq!(code, 201, "{made}");
    assert!(made.get("tools").is_none(), "도구 칸 없음(#1d) {made}");
    let (code, list) = call(port, &h, "GET", "/api/agents", "").await;
    assert_eq!(code, 200);
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["name"], "review");
    // 같은 이름 409, 없는 폴더 · 상대 경로 · 빈 이름 400.
    assert_eq!(call(port, &h, "POST", "/api/agents", &body).await.0, 409);
    for bad in [
        serde_json::json!({ "name": "x", "folder": format!("{folder}/없는폴더"), "engine": "claude" }),
        serde_json::json!({ "name": "x", "folder": ".", "engine": "claude" }),
        serde_json::json!({ "name": " ", "folder": folder, "engine": "claude" }),
    ] {
        let (code, r) = call(port, &h, "POST", "/api/agents", &bad.to_string()).await;
        assert_eq!(code, 400, "{bad} → {r}");
    }
    // 상위 한 단계 읽기(#05-2) — 기본 끔, 켜면 `parent_dir` = 바로 위, PATCH 로 끔.
    assert_eq!((made["parent_read"].as_bool(), &made["parent_dir"]), (Some(false), &serde_json::Value::Null));
    let up = std::env::temp_dir().join(format!("an-api-parent-{}", std::process::id()));
    std::fs::create_dir_all(up.join("work")).unwrap();
    let wide = serde_json::json!({ "name": "wide", "folder": up.join("work"), "parent_read": true, "engine": "claude" }).to_string();
    let (code, w) = call(port, &h, "POST", "/api/agents", &wide).await;
    assert_eq!((code, w["parent_read"].as_bool(), w["parent_dir"].as_str()), (201, Some(true), Some(up.display().to_string().as_str())), "{w}");
    let wpath = format!("/api/agents/{}", w["id"]);
    let (code, w) = call(port, &h, "PATCH", &wpath, r#"{"parent_read":false}"#).await;
    assert_eq!((code, w["parent_read"].as_bool(), &w["parent_dir"]), (200, Some(false), &serde_json::Value::Null), "{w}");
    assert_eq!(call(port, &h, "DELETE", &wpath, "").await.0, 204);
    std::fs::remove_dir_all(&up).unwrap();
    // 셸 명령 실행 허용(#05-3) — 기본 끔, 켜서 등록 · PATCH 로 끔 · 다른 칸만 고치면 그대로.
    assert_eq!(made["shell"].as_bool(), Some(false));
    let sh = serde_json::json!({ "name": "sh", "folder": folder, "shell": true, "engine": "claude" }).to_string();
    let (code, s) = call(port, &h, "POST", "/api/agents", &sh).await;
    assert_eq!((code, s["shell"].as_bool()), (201, Some(true)), "{s}");
    let first = s.clone();
    let spath = format!("/api/agents/{}", s["id"]);
    let (_, s) = call(port, &h, "PATCH", &spath, r#"{"prompt":"x"}"#).await;
    assert_eq!(s["shell"].as_bool(), Some(true), "{s}");
    let (code, s) = call(port, &h, "PATCH", &spath, r#"{"shell":false}"#).await;
    assert_eq!((code, s["shell"].as_bool()), (200, Some(false)), "{s}");
    assert_eq!(call(port, &h, "DELETE", &spath, "").await.0, 204);
    // 같은 이름으로 다시 등록(#1z-8 R2) — 가장 큰 id 를 지운 뒤라 id 는 다시 쓰여도 등록 세대 `uid` 는 다르다(웹UI 저장 전 값의 주인).
    let (code, again) = call(port, &h, "POST", "/api/agents", &sh).await;
    assert_eq!((code, &again["id"]), (201, &first["id"]), "{again}");
    assert!(again["uid"].as_str().is_some_and(|u| !u.is_empty()) && again["uid"] != first["uid"], "{first} {again}");
    assert_eq!(call(port, &h, "DELETE", &spath, "").await.0, 204);
    // 아이콘 색(#1z-7) — 기본 agent-tile, 목록 안 값은 바뀌고 다시 읽어도 남음, 목록 밖 400 · 그대로.
    assert_eq!(made["color"].as_str(), Some("white"), "새 에이전트 처음 색");
    let cpath = format!("/api/agents/{}", made["id"]);
    let (code, c) = call(port, &h, "PATCH", &cpath, r#"{"color":"peer-4"}"#).await;
    assert_eq!((code, c["color"].as_str(), &c["folder"]), (200, Some("peer-4"), &made["folder"]), "{c}");
    let (code, c) = call(port, &h, "PATCH", &cpath, r##"{"color":"#ff0000"}"##).await;
    assert_eq!(code, 400, "{c}");
    let (_, list) = call(port, &h, "GET", "/api/agents", "").await;
    let mine = list.as_array().unwrap().iter().find(|a| a["id"] == made["id"]).unwrap();
    assert_eq!(mine["color"].as_str(), Some("peer-4"), "{list}");
    let path = format!("/api/agents/{}", made["id"]);
    assert_eq!(call(port, &h, "DELETE", &path, "").await.0, 204);
    assert_eq!(call(port, &h, "DELETE", &path, "").await.0, 404);
    let (_, list) = call(port, &h, "GET", "/api/agents", "").await;
    assert!(list.as_array().unwrap().is_empty());
}

/// 아이콘 — 등록: 생략 = 세트 안 무작위 · 지정 = 그 값 · 밖 400. PATCH: 안 값 저장 · 다시 읽어도 남음 · 밖 400 · 그대로.
#[tokio::test(flavor = "multi_thread")]
async fn agent_icon_api() {
    let a = side("icon").await;
    let (port, h) = web(a.chat.clone()).await;
    let folder = a.paths.root().display().to_string();
    let icons = an_core::agents::ICONS;
    let (code, auto) = call(port, &h, "POST", "/api/agents", &serde_json::json!({ "name": "auto", "folder": folder, "engine": "claude" }).to_string()).await;
    assert_eq!(code, 201, "{auto}");
    assert!(auto["icon"].as_str().is_some_and(|i| icons.contains(&i)), "{auto}");
    let (code, r) = call(port, &h, "POST", "/api/agents", &serde_json::json!({ "name": "bad", "folder": folder, "engine": "claude", "icon": "../x" }).to_string()).await;
    assert_eq!(code, 400, "{r}");
    let (code, owl) = call(port, &h, "POST", "/api/agents", &serde_json::json!({ "name": "owl", "folder": folder, "engine": "claude", "icon": "ai_03" }).to_string()).await;
    assert_eq!((code, owl["icon"].as_str()), (201, Some("ai_03")), "{owl}");
    let path = format!("/api/agents/{}", auto["id"]);
    let (code, c) = call(port, &h, "PATCH", &path, r#"{"icon":"ai_04"}"#).await;
    assert_eq!((code, c["icon"].as_str(), &c["uid"]), (200, Some("ai_04"), &auto["uid"]), "{c}");
    let (code, c) = call(port, &h, "PATCH", &path, r#"{"icon":"owl"}"#).await;
    assert_eq!(code, 400, "{c}");
    let (_, list) = call(port, &h, "GET", "/api/agents", "").await;
    let mine = list.as_array().unwrap().iter().find(|x| x["id"] == auto["id"]).unwrap();
    assert_eq!(mine["icon"].as_str(), Some("ai_04"), "{list}");
}

/// 실행 도구(#1z-9) — 필수(없으면 422 · 모르는 값 400) · 바꾸지 않음(PATCH 400) · Codex 에 Claude 전용 옵션 400 · Git 확인 건너뜀 기본 켬 · 끔 · 켬.
#[tokio::test(flavor = "multi_thread")]
async fn agents_engine_api() {
    let a = side("engine").await;
    let (port, h) = web(a.chat.clone()).await;
    let folder = a.paths.root().display().to_string();
    let post = |v: serde_json::Value| v.to_string();
    let (code, r) = call(port, &h, "POST", "/api/agents", &post(serde_json::json!({ "name": "n", "folder": folder }))).await;
    assert_eq!(code, 422, "도구 없음 → {r}");
    let (code, r) = call(port, &h, "POST", "/api/agents", &post(serde_json::json!({ "name": "n", "folder": folder, "engine": "gemini" }))).await;
    assert_eq!(code, 400, "모르는 도구 → {r}");
    for (k, v) in [("parent_read", true), ("shell", true)] {
        let mut b = serde_json::json!({ "name": "n", "folder": folder, "engine": "codex" });
        b[k] = v.into();
        let (code, r) = call(port, &h, "POST", "/api/agents", &b.to_string()).await;
        assert_eq!(code, 400, "Codex + {k} → {r}");
    }
    let (code, cx) = call(port, &h, "POST", "/api/agents", &post(serde_json::json!({ "name": "cx", "folder": folder, "engine": "codex" }))).await;
    assert_eq!((code, cx["engine"].as_str(), cx["skip_git"].as_bool()), (201, Some("codex"), Some(true)), "{cx}");
    let path = format!("/api/agents/{}", cx["id"]);
    let (code, r) = call(port, &h, "PATCH", &path, r#"{"engine":"claude"}"#).await;
    assert_eq!(code, 400, "도구 바꾸기 → {r}");
    let (code, r) = call(port, &h, "PATCH", &path, r#"{"shell":true}"#).await;
    assert_eq!(code, 400, "Codex 에 셸 → {r}");
    let (code, r) = call(port, &h, "PATCH", &path, r#"{"skip_git":false}"#).await;
    assert_eq!((code, r["skip_git"].as_bool(), r["engine"].as_str(), &r["uid"]), (200, Some(false), Some("codex"), &cx["uid"]), "끔 · 세대 그대로 {r}");
    let (_, list) = call(port, &h, "GET", "/api/agents", "").await;
    assert_eq!(list[0]["skip_git"].as_bool(), Some(false), "{list}");
    let (code, cl) = call(port, &h, "POST", "/api/agents", &post(serde_json::json!({ "name": "cl", "folder": folder, "engine": "claude", "shell": true }))).await;
    assert_eq!((code, cl["engine"].as_str(), cl["shell"].as_bool()), (201, Some("claude"), Some(true)), "{cl}");
}

/// 대화의 메시지가 `n` 개가 될 때까지(최대 5초).
async fn messages(port: u16, h: &[(&str, String)], conv: i64, n: usize) -> serde_json::Value {
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let (code, ms) = call(
            port,
            h,
            "GET",
            &format!("/api/conversations/{conv}/messages"),
            "",
        )
        .await;
        assert_eq!(code, 200, "{ms}");
        if ms.as_array().unwrap().len() >= n {
            return ms;
        }
        assert!(Instant::now() < until, "메시지 {n} 개를 기다렸다: {ms}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn conversation_api_roundtrip() {
    let (a, b) = (side("conv-a").await, side("conv-b").await);
    let code = b.node.open_window(PAIRING_WINDOW);
    let pb = a.node.add(b.addr, Some(code)).await.unwrap();
    let pa = b.node.peers().unwrap().remove(0);
    a.node.approve(pb.id).await.unwrap();
    b.node.approve(pa.id).await.unwrap();
    agents::add(&db::open(&b.paths.db_file()).unwrap(), "review", ".", "").unwrap();
    // B 의 알림(S9) — 받은 요청이 `message` 알림으로 나간다.
    let notifier = Notifier::new(db::open(&b.paths.db_file()).unwrap(), |_| {}).unwrap();
    notifier.set_enabled(true).unwrap();
    let mut notices = notifier.subscribe();
    let n = notifier.clone();
    b.node.on_event(move |e| n.on_event(&e));

    let (port, h) = web(a.chat.clone()).await;
    let (code, r) = call(port, &h, "GET", &format!("/api/peers/{}/agents", pb.id), "").await;
    assert_eq!(code, 200, "{r}");
    assert_eq!(r["names"], serde_json::json!(["review"]));
    assert!(r["icons"][0].as_str().is_some_and(|i| an_core::agents::ICONS.contains(&i)), "이름과 같은 차례의 아이콘 열쇠: {r}");

    let body = serde_json::json!({ "peer_id": pb.id, "agent": "review", "text": "안녕" });
    let (code, r) = call(port, &h, "POST", "/api/conversations", &body.to_string()).await;
    assert_eq!(code, 201, "{r}");
    let conv = r["conversation"]["id"].as_i64().unwrap();
    assert_eq!(r["message"]["state"], "sent");
    let ms = messages(port, &h, conv, 2).await;
    assert_eq!(ms[1]["author"], "agent");
    assert_eq!(ms[1]["text"], "답: 안녕");
    assert_eq!(ms[1]["state"], "done");

    // 이어 쓰기 — 같은 대화.
    let path = format!("/api/conversations/{conv}/messages");
    let (code, r) = call(port, &h, "POST", &path, r#"{"text":"이어서"}"#).await;
    assert_eq!(code, 201, "{r}");
    assert_eq!(r["conversation"]["id"], conv);
    let ms = messages(port, &h, conv, 4).await;
    assert_eq!(ms[3]["text"], "답: 이어서");
    // 개요 미리보기(#1z-4) — `limit` = 마지막 N 개(오래된 것부터), N 이 많으면 전부, 범위 밖 400.
    let (code, tail) = call(port, &h, "GET", &format!("{path}?limit=2"), "").await;
    assert_eq!(code, 200, "{tail}");
    assert_eq!(
        (tail[0]["text"].as_str(), tail[1]["text"].as_str(), tail.as_array().unwrap().len()),
        (Some("이어서"), Some("답: 이어서"), 2)
    );
    let (_, all) = call(port, &h, "GET", &format!("{path}?limit=9"), "").await;
    assert_eq!(all.as_array().unwrap().len(), 4);
    for bad in ["0", "501", "x"] {
        assert_eq!(call(port, &h, "GET", &format!("{path}?limit={bad}"), "").await.0, 400, "limit={bad}");
    }

    let (_, list) = call(port, &h, "GET", "/api/conversations", "").await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(
        (list[0]["dir"].as_str(), list[0]["peer_id"].as_i64()),
        (Some("out"), Some(pb.id))
    );
    let notice = notices.try_recv().unwrap();
    assert_eq!(notice.kind, "message");

    // 너무 긴 본문 400 · 없는 대화 404 · 없는 에이전트는 상대 거절.
    let long = serde_json::json!({ "text": "가".repeat(6000) }).to_string();
    assert_eq!(call(port, &h, "POST", &path, &long).await.0, 400);
    assert_eq!(
        call(
            port,
            &h,
            "POST",
            "/api/conversations/999/messages",
            r#"{"text":"x"}"#
        )
        .await
        .0,
        404
    );
    let body = serde_json::json!({ "peer_id": pb.id, "agent": "nope", "text": "x" });
    let (code, r) = call(port, &h, "POST", "/api/conversations", &body.to_string()).await;
    assert_ne!(code, 201);
    assert!(
        r["error"].as_str().unwrap().contains("unknown_agent"),
        "{r}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn conversation_summaries_and_message_meta() {
    let (a, b) = (side("sum-a").await, side("sum-b").await);
    let code = b.node.open_window(PAIRING_WINDOW);
    let pb = a.node.add(b.addr, Some(code)).await.unwrap();
    let pa = b.node.peers().unwrap().remove(0);
    a.node.approve(pb.id).await.unwrap();
    b.node.approve(pa.id).await.unwrap();
    agents::add(&db::open(&b.paths.db_file()).unwrap(), "review", ".", "").unwrap();
    let (port, h) = web(a.chat.clone()).await;
    let body =
        serde_json::json!({ "peer_id": pb.id, "agent": "review", "text": "스키마 초안을 잡아 줘" });
    let (_, r) = call(port, &h, "POST", "/api/conversations", &body.to_string()).await;
    let conv = r["conversation"]["id"].as_i64().unwrap();
    let ms = messages(port, &h, conv, 2).await;
    // 메시지: 시각 · 원 요청 대응 · 실행 정보(대역 2턴 · 1.5초).
    assert!(ms[0]["created_at"].as_i64().unwrap() > 0);
    assert_eq!(ms[0]["reply_to"], serde_json::Value::Null);
    assert_eq!(ms[1]["reply_to"], ms[0]["id"]);
    assert_eq!(
        (ms[1]["turns"].as_i64(), ms[1]["duration_ms"].as_i64()),
        (Some(2), Some(1500))
    );
    // 목록: 제목 = 첫 메시지 앞부분 · 마지막 상태 · 시각.
    let (code, list) = call(port, &h, "GET", "/api/conversations", "").await;
    assert_eq!(code, 200, "{list}");
    assert_eq!(list[0]["title"], "스키마 초안을 잡아 줘");
    assert_eq!(list[0]["last_state"], "done");
    assert!(list[0]["last_at"].as_i64().unwrap() > 0);
    // 대화방 미리보기(#1j) — 마지막 글 = 상대 에이전트 답.
    let last = &list[0]["last"];
    assert_eq!(
        (&last["text"], &last["author"], &last["mine"]),
        (
            &ms[1]["text"],
            &serde_json::json!("agent"),
            &serde_json::json!(false)
        ),
        "{last}"
    );
    assert_eq!(
        last["via"],
        serde_json::Value::Null,
        "웹UI 글 — CLI 출처 아님(라운드 2 `via`)"
    );
    // 화면 로직 모듈도 같은 guard 뒤에서 나간다.
    let (code, raw) = common::send(port, "GET", "/js/logic/message.js", &h[..3]).await;
    assert_eq!(code, 200);
    assert!(raw.contains("export function timeline"), "logic/message.js 본문");
}

#[tokio::test(flavor = "multi_thread")]
async fn conversation_post_targets() {
    let (a, b) = (side("pt-a").await, side("pt-b").await);
    let code = b.node.open_window(PAIRING_WINDOW);
    let pb = a.node.add(b.addr, Some(code)).await.unwrap();
    let pa = b.node.peers().unwrap().remove(0);
    a.node.approve(pb.id).await.unwrap();
    b.node.approve(pa.id).await.unwrap();
    agents::add(&db::open(&b.paths.db_file()).unwrap(), "review", ".", "").unwrap();
    let (port_a, ha) = web(a.chat.clone()).await;
    let (port_b, hb) = web(b.chat.clone()).await;
    let body = serde_json::json!({ "peer_id": pb.id, "agent": "review", "text": "질문" });
    let (_, r) = call(port_a, &ha, "POST", "/api/conversations", &body.to_string()).await;
    let conv_a = r["conversation"]["id"].as_i64().unwrap();
    messages(port_a, &ha, conv_a, 2).await;
    // A: 사람에게 보내기는 없다(D23 개정) — 400, 이력에 남지 않는다.
    let path_a = format!("/api/conversations/{conv_a}/messages");
    let (code, r) = call(
        port_a,
        &ha,
        "POST",
        &path_a,
        r#"{"text":"A 메모","to":"human"}"#,
    )
    .await;
    assert_eq!(code, 400, "{r}");
    // B: 받은 대화(내 에이전트가 답함)에 쓴 글은 내 에이전트를 거치지 않고 양쪽 창에만 — 실행 없음.
    let (_, list) = call(port_b, &hb, "GET", "/api/conversations", "").await;
    let conv_b = list[0]["id"].as_i64().unwrap();
    let path_b = format!("/api/conversations/{conv_b}/messages");
    let (code, r) = call(
        port_b,
        &hb,
        "POST",
        &path_b,
        r#"{"text":"B 메모","to":"agent"}"#,
    )
    .await;
    assert_eq!(code, 201, "{r}");
    assert_eq!((r["message"]["exec"].as_bool(), r["message"]["mine"].as_bool()), (Some(false), Some(true)), "{r}");
    // A 이력: 질문 · 답 · B 메모(실행 없음) — 발화자 표시용 mine · exec.
    let ms = messages(port_a, &ha, conv_a, 3).await;
    let flags: Vec<_> = ms
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            (
                m["author"].as_str().unwrap().to_string(),
                m["mine"].as_bool().unwrap(),
                m["exec"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        flags,
        [
            ("human".to_string(), true, true),
            ("agent".to_string(), false, false),
            ("human".to_string(), false, false),
        ]
    );
    // B 쪽도 셋 — 내 에이전트는 B 메모에 답하지 않는다(답이 생길 틈을 둔 뒤 본다).
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(messages(port_b, &hb, conv_b, 3).await.as_array().unwrap().len(), 3);
    // 이상한 대상은 400.
    let (code, _) = call(port_a, &ha, "POST", &path_a, r#"{"text":"x","to":"robot"}"#).await;
    assert_eq!(code, 400);
}

#[tokio::test(flavor = "multi_thread")]
async fn relay_api() {
    let (a, b) = (side("ra-a").await, side("ra-b").await);
    let code = b.node.open_window(PAIRING_WINDOW);
    let pb = a.node.add(b.addr, Some(code)).await.unwrap();
    let pa = b.node.peers().unwrap().remove(0);
    a.node.approve(pb.id).await.unwrap();
    b.node.approve(pa.id).await.unwrap();
    agents::add(&db::open(&a.paths.db_file()).unwrap(), "mine", ".", "").unwrap();
    agents::add(&db::open(&b.paths.db_file()).unwrap(), "review", ".", "").unwrap();
    let (port_a, ha) = web(a.chat.clone()).await;
    let (port_b, hb) = web(b.chat.clone()).await;
    // 없는 내 에이전트 · 범위 밖 상한은 400.
    for bad in [
        serde_json::json!({ "peer_id": pb.id, "agent": "review", "text": "x", "relay_agent": "없음" }),
        serde_json::json!({ "peer_id": pb.id, "agent": "review", "text": "x", "relay_agent": "mine", "relay_cap": 0 }),
        serde_json::json!({ "peer_id": pb.id, "agent": "review", "text": "x", "relay_agent": "mine", "relay_cap": 51 }),
    ] {
        let (code, r) = call(port_a, &ha, "POST", "/api/conversations", &bad.to_string()).await;
        assert_eq!(code, 400, "{bad} → {r}");
    }
    let body = serde_json::json!({ "peer_id": pb.id, "agent": "review", "text": "시작", "relay_agent": "mine", "relay_cap": 1 });
    let (code, r) = call(port_a, &ha, "POST", "/api/conversations", &body.to_string()).await;
    assert_eq!(code, 201, "{r}");
    assert_eq!(r["conversation"]["relay_agent"], "mine");
    assert_eq!(r["conversation"]["relay_cap"], 1);
    let conv_a = r["conversation"]["id"].as_i64().unwrap();
    // 상한 1: 사람 → B 답 → 내 답(B 에 기록만) → 멈춤.
    messages(port_a, &ha, conv_a, 3).await;
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let (_, list) = call(port_a, &ha, "GET", "/api/conversations", "").await;
        if list[0]["relay_on"] == false {
            assert_eq!(list[0]["relay_count"], 1);
            break;
        }
        assert!(Instant::now() < until, "{list}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    // 받은 쪽: 멈춤은 되고 재개는 400.
    let (_, list) = call(port_b, &hb, "GET", "/api/conversations", "").await;
    let path_b = format!("/api/conversations/{}/relay", list[0]["id"]);
    let (code, r) = call(port_b, &hb, "POST", &path_b, r#"{"on":false}"#).await;
    assert_eq!(
        (code, r["relay_blocked"].as_bool()),
        (200, Some(true)),
        "{r}"
    );
    assert_eq!(
        call(port_b, &hb, "POST", &path_b, r#"{"on":true}"#).await.0,
        400
    );
    // 연 쪽 재개 — 카운트 0, 받은 쪽 거절 해제.
    let path_a = format!("/api/conversations/{conv_a}/relay");
    let (code, r) = call(port_a, &ha, "POST", &path_a, r#"{"on":true}"#).await;
    assert_eq!(code, 200, "{r}");
    assert_eq!(
        (r["relay_on"].as_bool(), r["relay_count"].as_i64()),
        (Some(true), Some(0))
    );
    let (_, list) = call(port_b, &hb, "GET", "/api/conversations", "").await;
    assert_eq!(list[0]["relay_blocked"], false);
    messages(port_a, &ha, conv_a, 5).await;
    // 보통 대화는 자동 왕복이 아니다 — 재개 400.
    let body = serde_json::json!({ "peer_id": pb.id, "agent": "review", "text": "보통" });
    let (_, r) = call(port_a, &ha, "POST", "/api/conversations", &body.to_string()).await;
    assert_eq!(r["conversation"]["relay_agent"], serde_json::Value::Null);
    let path = format!("/api/conversations/{}/relay", r["conversation"]["id"]);
    assert_eq!(
        call(port_a, &ha, "POST", &path, r#"{"on":true}"#).await.0,
        400
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn relay_cap_default_from_settings() {
    let (a, b) = (side("rd-a").await, side("rd-b").await);
    let code = b.node.open_window(PAIRING_WINDOW);
    let pb = a.node.add(b.addr, Some(code)).await.unwrap();
    let pa = b.node.peers().unwrap().remove(0);
    a.node.approve(pb.id).await.unwrap();
    b.node.approve(pa.id).await.unwrap();
    let a_db = db::open(&a.paths.db_file()).unwrap();
    agents::add(&a_db, "mine", ".", "").unwrap();
    agents::add(&db::open(&b.paths.db_file()).unwrap(), "review", ".", "").unwrap();
    let (port_a, ha) = web(a.chat.clone()).await;
    let start = serde_json::json!({ "peer_id": pb.id, "agent": "review", "text": "x", "relay_agent": "mine" })
        .to_string();
    // 설정이 없으면 10, 있으면 그 값.
    let (_, r) = call(port_a, &ha, "POST", "/api/conversations", &start).await;
    assert_eq!(r["conversation"]["relay_cap"], 10, "{r}");
    an_core::settings::set(&a_db, an_agent::chat::RELAY_CAP_KEY, "4").unwrap();
    let (_, r) = call(port_a, &ha, "POST", "/api/conversations", &start).await;
    assert_eq!(r["conversation"]["relay_cap"], 4, "{r}");
}

#[tokio::test(flavor = "multi_thread")]
async fn session_relay_cap_default_from_settings() {
    let (a, b) = (side("sd-a").await, side("sd-b").await);
    let code = b.node.open_window(PAIRING_WINDOW);
    let pb = a.node.add(b.addr, Some(code)).await.unwrap();
    let pa = b.node.peers().unwrap().remove(0);
    a.node.approve(pb.id).await.unwrap();
    b.node.approve(pa.id).await.unwrap();
    let a_db = db::open(&a.paths.db_file()).unwrap();
    agents::add(&a_db, "mine", ".", "").unwrap();
    let (port_a, ha) = web(a.chat.clone()).await;
    // 글 없는 세션 생성도 같은 기본값 — 설정이 없으면 10, 있으면 그 값.
    let start = serde_json::json!({ "peer_id": pb.id, "agent": "review", "relay_agent": "mine" }).to_string();
    let (s, r) = call(port_a, &ha, "POST", "/api/conversations", &start).await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(r["conversation"]["relay_cap"], 10, "{r}");
    an_core::settings::set(&a_db, an_agent::chat::RELAY_CAP_KEY, "4").unwrap();
    let (s, r) = call(port_a, &ha, "POST", "/api/conversations", &start).await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(r["conversation"]["relay_cap"], 4, "{r}");
}

#[tokio::test(flavor = "multi_thread")]
async fn via_api() {
    let (a, b) = (side("via-a").await, side("via-b").await);
    let code = b.node.open_window(PAIRING_WINDOW);
    let pb = a.node.add(b.addr, Some(code)).await.unwrap();
    let pa = b.node.peers().unwrap().remove(0);
    a.node.approve(pb.id).await.unwrap();
    b.node.approve(pa.id).await.unwrap();
    agents::add(&db::open(&b.paths.db_file()).unwrap(), "review", ".", "").unwrap();
    let (port, h) = web(a.chat.clone()).await;
    // CLI 출처 — 새 대화 · 이어 쓰기 모두 via 가 남고, 웹UI 글은 null.
    let body =
        serde_json::json!({ "peer_id": pb.id, "agent": "review", "text": "질문", "via": "cli" });
    let (code, r) = call(port, &h, "POST", "/api/conversations", &body.to_string()).await;
    assert_eq!(code, 201, "{r}");
    assert_eq!(r["message"]["via"], "cli");
    let conv = r["conversation"]["id"].as_i64().unwrap();
    let ms = messages(port, &h, conv, 2).await;
    assert_eq!(
        (ms[0]["via"].as_str(), ms[1]["via"].as_str()),
        (Some("cli"), None)
    );
    assert_eq!(
        ms[1]["reply_to"], ms[0]["id"],
        "답은 질문의 로컬 id 를 가리킨다"
    );
    let path = format!("/api/conversations/{conv}/messages");
    let (code, r) = call(port, &h, "POST", &path, r#"{"text":"메모","via":"cli"}"#).await;
    assert_eq!(code, 201, "{r}");
    assert_eq!(r["message"]["via"], "cli");
    let (code, r) = call(port, &h, "POST", &path, r#"{"text":"웹"}"#).await;
    assert_eq!(code, 201, "{r}");
    assert!(r["message"]["via"].is_null());
    // 모르는 출처는 거부.
    let (code, _) = call(port, &h, "POST", &path, r#"{"text":"x","via":"web"}"#).await;
    assert_eq!(code, 400);
    let body = serde_json::json!({ "peer_id": pb.id, "agent": "review", "text": "q", "via": "cli", "relay_agent": "dev" });
    assert_eq!(
        call(port, &h, "POST", "/api/conversations", &body.to_string())
            .await
            .0,
        400,
        "자동 왕복 시작의 via 는 버리지 않고 거절"
    );
    let body = serde_json::json!({ "peer_id": pb.id, "agent": "review", "text": "q", "via": "x" });
    assert_eq!(
        call(port, &h, "POST", "/api/conversations", &body.to_string())
            .await
            .0,
        400
    );
}

/// 두 쪽을 페어링 — `(a 가 본 b, b 가 본 a)`.
async fn pair_sides(a: &Side, b: &Side) -> (an_core::peers::Peer, an_core::peers::Peer) {
    let code = b.node.open_window(PAIRING_WINDOW);
    let pb = a.node.add(b.addr, Some(code)).await.unwrap();
    let pa = b
        .node
        .peers()
        .unwrap()
        .into_iter()
        .find(|p| p.name == a.node.me().name)
        .unwrap();
    a.node.approve(pb.id).await.unwrap();
    b.node.approve(pa.id).await.unwrap();
    (pb, pa)
}

/// 관람자 API(#1o) — A 가 B 와의 대화에 C 를 넣으면 대화 JSON `observers`, C 목록에 `dir: shared` 사본(`share.other` · 글 `owner`), B 에 `watchers`.
/// 사본 · 원 상대 · 없는 상대 거절, 빼기 · 나가기 204 · 다시 빼기 404.
#[tokio::test(flavor = "multi_thread")]
async fn share_observer_api() {
    let (a, b, c) = (
        side("share-a").await,
        side("share-b").await,
        side("share-c").await,
    );
    let (pb, _) = pair_sides(&a, &b).await;
    let (pc, _) = pair_sides(&a, &c).await;
    agents::add(&db::open(&b.paths.db_file()).unwrap(), "review", ".", "").unwrap();
    let (port, h) = web(a.chat.clone()).await;
    let body = serde_json::json!({ "peer_id": pb.id, "agent": "review", "text": "빌드 명령은?" });
    let (code, r) = call(port, &h, "POST", "/api/conversations", &body.to_string()).await;
    assert_eq!(code, 201, "{r}");
    let conv = r["conversation"]["id"].as_i64().unwrap();
    messages(port, &h, conv, 2).await;

    let path = format!("/api/conversations/{conv}/observers");
    // 원 상대 · 없는 상대는 거절.
    let (code, r) = call(
        port,
        &h,
        "POST",
        &path,
        &serde_json::json!({ "peer_id": pb.id }).to_string(),
    )
    .await;
    assert_eq!(code, 400, "{r}");
    let (code, _) = call(port, &h, "POST", &path, r#"{"peer_id":999}"#).await;
    assert!(matches!(code, 400 | 404), "{code}");
    let add = serde_json::json!({ "peer_id": pc.id }).to_string();
    let (code, r) = call(port, &h, "POST", &path, &add).await;
    assert_eq!(code, 204, "{r}");
    assert_eq!(
        call(port, &h, "POST", &path, &add).await.0,
        409,
        "이미 관람자"
    );
    let (_, list) = call(port, &h, "GET", "/api/conversations", "").await;
    assert_eq!(list[0]["observers"], serde_json::json!([pc.id]));

    // C — 사본이 이력과 함께 온다.
    let (cport, ch) = web(c.chat.clone()).await;
    let until = Instant::now() + Duration::from_secs(10);
    let copy = loop {
        let (_, list) = call(cport, &ch, "GET", "/api/conversations", "").await;
        if let Some(x) = list
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["dir"] == "shared")
        {
            let id = x["id"].as_i64().unwrap();
            let (_, ms) = call(
                cport,
                &ch,
                "GET",
                &format!("/api/conversations/{id}/messages"),
                "",
            )
            .await;
            if ms.as_array().unwrap().len() >= 2 {
                break (x.clone(), ms);
            }
        }
        assert!(Instant::now() < until, "사본을 기다렸다");
        tokio::time::sleep(Duration::from_millis(100)).await;
    };
    let (cx, ms) = copy;
    assert_eq!(cx["share"]["other"], "user-share-b");
    assert_eq!(cx["share"]["owner_dir"], "out");
    assert!(cx["share"]["ended"].is_null());
    assert!(cx.get("observers").is_none(), "사본에는 관람자 칸 없음");
    assert_eq!(
        (ms[0]["owner"].as_bool(), ms[1]["owner"].as_bool()),
        (Some(true), Some(false))
    );
    let cid = cx["id"].as_i64().unwrap();
    // 사본은 다시 공유 · 글쓰기 불가.
    let (code, _) = call(
        cport,
        &ch,
        "POST",
        &format!("/api/conversations/{cid}/observers"),
        r#"{"peer_id":1}"#,
    )
    .await;
    assert_eq!(code, 400);
    let (code, _) = call(
        cport,
        &ch,
        "POST",
        &format!("/api/conversations/{cid}/messages"),
        r#"{"text":"x"}"#,
    )
    .await;
    assert_eq!(code, 400);

    // B — 관람자 수.
    let (bport, bh) = web(b.chat.clone()).await;
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        let (_, list) = call(bport, &bh, "GET", "/api/conversations", "").await;
        if list[0]["watchers"] == 1 {
            break;
        }
        assert!(Instant::now() < until, "관람자 수를 기다렸다: {list}");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    // 나가기(C) → A 관람자 비고 사본은 '공유 해제됨'. 나간 뒤 A 의 빼기는 404.
    assert_eq!(
        call(
            cport,
            &ch,
            "POST",
            &format!("/api/conversations/{cid}/leave"),
            ""
        )
        .await
        .0,
        204
    );
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        let (_, list) = call(port, &h, "GET", "/api/conversations", "").await;
        if list[0]["observers"] == serde_json::json!([]) {
            break;
        }
        assert!(Instant::now() < until, "나가기를 기다렸다: {list}");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let (_, list) = call(cport, &ch, "GET", "/api/conversations", "").await;
    assert_eq!(list[0]["share"]["ended"], true);
    assert_eq!(
        call(port, &h, "DELETE", &format!("{path}/{}", pc.id), "")
            .await
            .0,
        404
    );
    // 다시 넣고 빼기 204.
    assert_eq!(call(port, &h, "POST", &path, &add).await.0, 204);
    assert_eq!(
        call(port, &h, "DELETE", &format!("{path}/{}", pc.id), "")
            .await
            .0,
        204
    );
}

/// 대화 나가기 · 삭제 경로(#1w) — 모든 대화 나가기 204(목록 `left_at`), 도는 실행이 있으면 409(나가기 · 삭제), 삭제 204 뒤 목록에서 사라짐 · 다시 404.
#[tokio::test(flavor = "multi_thread")]
async fn leave_and_delete_routes() {
    let (a, b) = (side("leave-a").await, side("leave-b").await);
    let (pb, _) = pair_sides(&a, &b).await;
    agents::add(&db::open(&b.paths.db_file()).unwrap(), "review", ".", "").unwrap();
    let (port, h) = web(a.chat.clone()).await;
    let body = serde_json::json!({ "peer_id": pb.id, "agent": "review", "text": "질문" });
    let (code, r) = call(port, &h, "POST", "/api/conversations", &body.to_string()).await;
    assert_eq!(code, 201, "{r}");
    let conv = r["conversation"]["id"].as_i64().unwrap();
    messages(port, &h, conv, 2).await;
    let (_, list) = call(port, &h, "GET", "/api/conversations", "").await;
    assert!(list[0]["left_at"].is_null() && list[0]["peer_left_at"].is_null(), "{list}");
    // 도는 실행(이 PC) — 나가기 · 삭제 409.
    let db = db::open(&a.paths.db_file()).unwrap();
    db.execute(
        "UPDATE messages SET state = 'running' WHERE conversation_id = ?1 AND author = 'agent'",
        [conv],
    )
    .unwrap();
    let leave = format!("/api/conversations/{conv}/leave");
    let one = format!("/api/conversations/{conv}");
    let (code, r) = call(port, &h, "POST", &leave, "").await;
    assert_eq!(code, 409, "{r}");
    assert!(r["error"].as_str().unwrap().contains("실행이 끝난 뒤"), "{r}");
    assert_eq!(call(port, &h, "DELETE", &one, "").await.0, 409);
    db.execute(
        "UPDATE messages SET state = 'done' WHERE conversation_id = ?1 AND author = 'agent'",
        [conv],
    )
    .unwrap();
    assert_eq!(call(port, &h, "POST", &leave, "").await.0, 204);
    let (_, list) = call(port, &h, "GET", "/api/conversations", "").await;
    assert!(list[0]["left_at"].is_i64(), "{list}");
    // 나간 대화는 읽기 전용.
    let (code, _) = call(
        port,
        &h,
        "POST",
        &format!("/api/conversations/{conv}/messages"),
        r#"{"text":"더"}"#,
    )
    .await;
    assert_eq!(code, 400);
    assert_eq!(call(port, &h, "DELETE", &one, "").await.0, 204);
    let (_, list) = call(port, &h, "GET", "/api/conversations", "").await;
    assert!(list.as_array().unwrap().is_empty(), "{list}");
    assert_eq!(call(port, &h, "DELETE", &one, "").await.0, 404);
    assert_eq!(call(port, &h, "POST", &leave, "").await.0, 404);
}

/// 세부정보 '대화 정보'(#1z-10) — 받은 대화 = 실행 도구 · 폴더 · 마지막 실행 명령, 보낸 대화 = 없음(기간 · 컨텍스트만), 없는 대화 404.
/// 실행 명령은 이 응답에만 — 대화 목록 · 글 목록에 없다.
#[tokio::test(flavor = "multi_thread")]
async fn conv_info_api() {
    let (a, b) = (side("info-a").await, side("info-b").await);
    let (pb, _) = pair_sides(&a, &b).await;
    agents::add(&db::open(&b.paths.db_file()).unwrap(), "review", ".", "").unwrap();
    let (pa_port, ha) = web(a.chat.clone()).await;
    let body = serde_json::json!({ "peer_id": pb.id, "agent": "review", "text": "안녕" });
    let (code, r) = call(pa_port, &ha, "POST", "/api/conversations", &body.to_string()).await;
    assert_eq!(code, 201, "{r}");
    let out_id = r["conversation"]["id"].as_i64().unwrap();
    messages(pa_port, &ha, out_id, 2).await;

    let (port, h) = web(b.chat.clone()).await;
    let (_, list) = call(port, &h, "GET", "/api/conversations", "").await;
    let in_id = list[0]["id"].as_i64().unwrap();
    let (code, i) = call(port, &h, "GET", &format!("/api/conversations/{in_id}/info"), "").await;
    assert_eq!(code, 200, "{i}");
    assert_eq!(i["agent"], serde_json::json!({ "engine": "claude", "folder": "." }));
    let cmd = i["cmd"]["text"].as_str().expect("받은 대화 = 실행 명령");
    assert!(cmd.contains("-p") && cmd.contains("--session-id") && !cmd.contains("안녕"), "{cmd}");
    assert!(i["cmd"]["at"].as_i64().is_some());
    assert!(i["created_at"].as_i64().is_some() && i["last_at"].as_i64() >= i["created_at"].as_i64());
    assert_eq!((i["compacts"].as_i64(), i["clears"].as_i64(), &i["last_compact_at"]), (Some(0), Some(0), &serde_json::Value::Null));
    let (_, list) = call(port, &h, "GET", "/api/conversations", "").await;
    let (_, ms) = call(port, &h, "GET", &format!("/api/conversations/{in_id}/messages"), "").await;
    for v in [&list, &ms] {
        assert!(!v.to_string().contains("--session-id") && !v.to_string().contains("\"cmd\""), "목록에 명령 없음: {v}");
    }

    let (code, o) = call(pa_port, &ha, "GET", &format!("/api/conversations/{out_id}/info"), "").await;
    assert_eq!(code, 200, "{o}");
    assert_eq!((&o["agent"], &o["cmd"]), (&serde_json::Value::Null, &serde_json::Value::Null), "보낸 대화 = 기간 · 컨텍스트만");
    assert!(o["created_at"].as_i64().is_some());

    agents::remove(&db::open(&b.paths.db_file()).unwrap(), agents::by_name(&db::open(&b.paths.db_file()).unwrap(), "review").unwrap().unwrap().id).unwrap();
    let (_, gone) = call(port, &h, "GET", &format!("/api/conversations/{in_id}/info"), "").await;
    assert_eq!(gone["agent"], serde_json::Value::Null, "지운 에이전트");
    assert!(gone["cmd"]["text"].is_string(), "명령은 남는다");
    assert_eq!(call(port, &h, "GET", "/api/conversations/999/info", "").await.0, 404);
}

/// 흰색(투명 바탕) — 에이전트 아이콘 색으로 고르면 저장 · 다시 읽어도 남음, 세대 그대로.
#[tokio::test(flavor = "multi_thread")]
async fn white_color_agent() {
    let a = side("white").await;
    let (port, h) = web(a.chat.clone()).await;
    let folder = a.paths.root().display().to_string();
    let (code, made) = call(port, &h, "POST", "/api/agents", &serde_json::json!({ "name": "w", "folder": folder, "engine": "claude" }).to_string()).await;
    assert_eq!(code, 201, "{made}");
    let path = format!("/api/agents/{}", made["id"]);
    let (code, r) = call(port, &h, "PATCH", &path, r#"{"color":"white"}"#).await;
    assert_eq!((code, r["color"].as_str(), &r["uid"]), (200, Some("white"), &made["uid"]), "{r}");
    let (_, list) = call(port, &h, "GET", "/api/agents", "").await;
    assert_eq!(list[0]["color"].as_str(), Some("white"));
}

/// 폴더 보기 허용 — 등록 기본 끔 · 등록 때 켬 · PATCH 로 켜고 끔, 세대(세션) 그대로.
#[tokio::test(flavor = "multi_thread")]
async fn agent_browse_api() {
    let a = side("browse").await;
    let (port, h) = web(a.chat.clone()).await;
    let folder = a.paths.root().display().to_string();
    let (code, off) = call(port, &h, "POST", "/api/agents", &serde_json::json!({ "name": "off", "folder": folder, "engine": "claude" }).to_string()).await;
    assert_eq!((code, off["browse"].as_bool()), (201, Some(false)), "{off}");
    let (code, on) = call(port, &h, "POST", "/api/agents", &serde_json::json!({ "name": "on", "folder": folder, "engine": "codex", "browse": true }).to_string()).await;
    assert_eq!((code, on["browse"].as_bool()), (201, Some(true)), "Codex 도 같은 옵션 {on}");
    let path = format!("/api/agents/{}", off["id"]);
    let (code, r) = call(port, &h, "PATCH", &path, r#"{"browse":true}"#).await;
    assert_eq!((code, r["browse"].as_bool(), &r["uid"]), (200, Some(true), &off["uid"]), "켬 · 세대 그대로 {r}");
    let (code, r) = call(port, &h, "PATCH", &path, r#"{"browse":false}"#).await;
    assert_eq!((code, r["browse"].as_bool(), &r["uid"]), (200, Some(false), &off["uid"]), "끔 · 세대 그대로 {r}");
    assert!(!agents::by_name(&db::open(&a.paths.db_file()).unwrap(), "off").unwrap().unwrap().browse);
}
