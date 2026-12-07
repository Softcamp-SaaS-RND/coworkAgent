//! 레일 폴더 API(화면 이름 '필터') — 상대 · 그룹 타일 보기 묶음(이 PC 에만 · 상대 PC 로 가는 프레임 없음). `chat_api::routes` 가 함께 붙인다.
//! 폴더 순서는 `PUT /api/order`(kind `rail_folders`).
use an_agent::chat::Chat;
use an_core::rail_folders::{self, Folder};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, put};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewFolder {
    name: String,
}

/// `PATCH /api/rail-folders/{id}` — 준 항목만: 이름 · 펼침 · 색(`ICON_COLORS`). 다 없으면 400.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FolderPatch {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    open: Option<bool>,
    #[serde(default)]
    color: Option<String>,
}

/// `PUT /api/rail-folders/items` — 타일 하나를 폴더에 넣기(`folder` = 폴더 id) · 빼기(`null`).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Placement {
    kind: String,
    id: i64,
    folder: Option<i64>,
}

pub fn routes(chat: Arc<Chat>) -> Router {
    Router::new()
        .route("/api/rail-folders", get(list).post(add))
        .route("/api/rail-folders/items", put(place))
        .route("/api/rail-folders/{id}", patch(update).delete(remove))
        .with_state(chat)
}

fn folder_json(f: &Folder) -> Value {
    json!({
        "id": f.id, "name": f.name, "pos": f.pos, "open": f.open, "color": f.color,
        "items": f.items.iter().map(|(k, id)| json!({ "kind": k, "id": id })).collect::<Vec<_>>(),
    })
}

fn err(code: StatusCode, msg: &str) -> Response {
    (code, Json(json!({ "error": msg }))).into_response()
}

fn db_fail(e: an_core::db::Error) -> Response {
    err(StatusCode::BAD_GATEWAY, &e.to_string())
}

const TAKEN: &str = "같은 이름의 필터가 있습니다";
const MISSING: &str = "없는 필터";

async fn list(State(chat): State<Arc<Chat>>) -> Response {
    match rail_folders::list(&chat.db()) {
        Ok(fs) => Json(fs.iter().map(folder_json).collect::<Vec<_>>()).into_response(),
        Err(e) => db_fail(e),
    }
}

async fn add(State(chat): State<Arc<Chat>>, Json(req): Json<NewFolder>) -> Response {
    let name = match rail_folders::clean_name(&req.name) {
        Ok(n) => n,
        Err(m) => return err(StatusCode::BAD_REQUEST, &m),
    };
    let db = chat.db();
    match rail_folders::name_taken(&db, &name, None) {
        Ok(true) => return err(StatusCode::CONFLICT, TAKEN),
        Ok(false) => {}
        Err(e) => return db_fail(e),
    }
    match rail_folders::add(&db, &name) {
        Ok(f) => (StatusCode::CREATED, Json(folder_json(&f))).into_response(),
        Err(e) => db_fail(e),
    }
}

async fn update(State(chat): State<Arc<Chat>>, Path(id): Path<i64>, Json(req): Json<FolderPatch>) -> Response {
    if req.name.is_none() && req.open.is_none() && req.color.is_none() {
        return err(StatusCode::BAD_REQUEST, "name · open · color 중 하나를 준다");
    }
    let color = match req.color.as_deref().map(an_core::run_opts::clean_tile_color) {
        None => None,
        Some(Ok(c)) => Some(c),
        Some(Err(m)) => return err(StatusCode::BAD_REQUEST, &m),
    };
    let name = match req.name.as_deref().map(rail_folders::clean_name) {
        None => None,
        Some(Ok(n)) => Some(n),
        Some(Err(m)) => return err(StatusCode::BAD_REQUEST, &m),
    };
    let db = chat.db();
    let tx = match an_core::db::write_tx(&db) {
        Ok(t) => t,
        Err(e) => return db_fail(e),
    };
    let done = (|| -> Result<Result<Folder, Response>, an_core::db::Error> {
        if rail_folders::by_id(&tx, id)?.is_none() {
            return Ok(Err(err(StatusCode::NOT_FOUND, MISSING)));
        }
        if let Some(n) = &name {
            if rail_folders::name_taken(&tx, n, Some(id))? {
                return Ok(Err(err(StatusCode::CONFLICT, TAKEN)));
            }
            rail_folders::rename(&tx, id, n)?;
        }
        if let Some(o) = req.open {
            rail_folders::set_open(&tx, id, o)?;
        }
        if let Some(c) = &color {
            rail_folders::set_color(&tx, id, c)?;
        }
        Ok(Ok(rail_folders::by_id(&tx, id)?.expect("방금 본 폴더")))
    })();
    match done {
        Ok(Ok(f)) => match tx.commit() {
            Ok(()) => Json(folder_json(&f)).into_response(),
            Err(e) => db_fail(e),
        },
        Ok(Err(r)) => r,
        Err(e) => db_fail(e),
    }
}

async fn remove(State(chat): State<Arc<Chat>>, Path(id): Path<i64>) -> Response {
    match rail_folders::remove(&chat.db(), id) {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => err(StatusCode::NOT_FOUND, MISSING),
        Err(e) => db_fail(e),
    }
}

async fn place(State(chat): State<Arc<Chat>>, Json(req): Json<Placement>) -> Response {
    match rail_folders::put(&chat.db(), &req.kind, req.id, req.folder) {
        Ok(Ok(())) => StatusCode::NO_CONTENT.into_response(),
        Ok(Err(m)) => err(StatusCode::BAD_REQUEST, &m),
        Err(e) => db_fail(e),
    }
}
