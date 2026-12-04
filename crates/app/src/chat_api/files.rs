//! 에이전트 폴더 보기 API — 대화 에이전트 작업 폴더의 목록 · 텍스트 본문. 오류는 고정 코드(`error`)만 — 화면이 문구를 고른다.

use super::*;
use an_core::browse::BrowseError;

#[derive(Deserialize)]
pub(super) struct PathQuery {
    #[serde(default)]
    path: String,
}

fn browse_fail(e: BrowseError) -> Response {
    let status = match &e {
        BrowseError::Off => StatusCode::FORBIDDEN,
        BrowseError::Denied => StatusCode::NOT_FOUND,
        BrowseError::TooLarge => StatusCode::UNPROCESSABLE_ENTITY,
        BrowseError::Changed | BrowseError::OldPeer => StatusCode::CONFLICT,
        BrowseError::Io(err) => {
            log::warn!("폴더 보기 실패: {err}");
            StatusCode::BAD_GATEWAY
        }
    };
    (status, Json(json!({ "error": e.code() }))).into_response()
}

/// 본문 → 글자 — UTF-8(BOM 허용)이고 NUL 이 없을 때만.
pub fn text_of(bytes: &[u8]) -> Option<&str> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    if bytes.contains(&0) {
        return None;
    }
    std::str::from_utf8(bytes).ok()
}

/// `GET /api/conversations/{id}/files?path=` — 폴더 먼저 · 이름순, 1,000개까지(`more` = 잘림).
pub(super) async fn conversation_files(
    State(chat): State<Arc<Chat>>,
    Path(id): Path<i64>,
    Query(q): Query<PathQuery>,
) -> Response {
    match chat.conv_files(id, &q.path).await {
        Ok(l) => Json(json!({
            "entries": l.entries.iter().map(|e| json!({ "name": e.name, "dir": e.dir, "size": e.size })).collect::<Vec<_>>(),
            "more": l.more,
        }))
        .into_response(),
        Err(e) => browse_fail(e),
    }
}

/// `GET /api/conversations/{id}/file?path=` — 텍스트 본문(`binary` = 미리 볼 수 없음).
pub(super) async fn conversation_file(
    State(chat): State<Arc<Chat>>,
    Path(id): Path<i64>,
    Query(q): Query<PathQuery>,
) -> Response {
    match chat.conv_file(id, &q.path).await {
        Ok(f) => match text_of(&f.bytes) {
            Some(text) => Json(json!({ "text": text, "size": f.size })).into_response(),
            None => (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "error": "binary" }))).into_response(),
        },
        Err(e) => browse_fail(e),
    }
}
