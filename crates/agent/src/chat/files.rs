//! 에이전트 폴더 보기 — 대화의 에이전트 작업 폴더 목록 · 파일 본문. 보낸 대화 = 상대 PC 에 묻고(`Request::Files` · `Request::FileRead`),
//! 받은 대화 = 이 PC 폴더를 바로 읽는다. 상대 요청은 그 상대와의 받은 대화 · 폴더 보기를 허용한 에이전트만 받는다.
use super::{Chat, addr};
use an_core::agents;
use an_core::browse::{self, BrowseError, CHUNK, MAX_CHUNKS, MAX_ENTRIES, MAX_FILE};
use an_core::chat::{self, Conversation, Dir};
use an_core::peers::Peer;
use an_net::proto::{FileEntry, MAX_FRAME, Request, Response, decode_chunk, encode_chunk};
use std::io;
use std::path::PathBuf;

/// 목록 한 페이지의 직렬화 크기 상한 — 프레임 머리 · 필드 이름 몫을 남긴다.
const PAGE_BUDGET: usize = MAX_FRAME - 1024;
/// 목록 한 폴더의 페이지 수 상한 — 이름 255자(UTF-8 765바이트 · 제어 문자 이스케이프 포함 넉넉히 1.6 KiB)도 한 페이지에 약 40개라 1,000개는 25페이지 안.
const MAX_PAGES: usize = 64;

/// 상대가 준 항목 이름 — 경로 성분으로 쓸 수 있고(구분자 · 제어 문자 없음) 서식 문자(방향 바꾸기 등 — 확장자 위장)가 없으며 255자 이하.
fn remote_name_ok(name: &str) -> bool {
    browse::plain_name(name) && !name.chars().any(an_net::proto::is_format) && name.chars().count() <= 255
}

/// 상대 PC 폴더 보기는 한 번에 하나 — 여러 파일 · 폴더를 한꺼번에 열어도 상대의 IP 당 동시 연결 한도(`an_net::node::MAX_CONNS_PER_IP`)를 넘지 않게.
fn remote_gate() -> &'static tokio::sync::Mutex<()> {
    static GATE: std::sync::OnceLock<tokio::sync::Mutex<()>> = std::sync::OnceLock::new();
    GATE.get_or_init(|| tokio::sync::Mutex::new(()))
}

/// 파일 본문 — 받은 바이트 그대로(텍스트 판정은 화면 쪽).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileBody {
    pub size: u64,
    pub bytes: Vec<u8>,
}

/// 상대가 준 오류 코드 → 보기 오류. 모르는 코드 · 대화 없음 · 나감은 보기 꺼짐으로.
fn remote_error(code: &str) -> BrowseError {
    match code {
        "files_denied" => BrowseError::Denied,
        "too_large" => BrowseError::TooLarge,
        "changed" => BrowseError::Changed,
        "retry" => BrowseError::Io(io::Error::other("상대가 잠시 처리하지 못했다")),
        _ => BrowseError::Off,
    }
}

fn io_err(e: io::Error) -> BrowseError {
    BrowseError::Io(e)
}

impl Chat {
    /// 이 PC 대화 id → (대화, 읽을 폴더 — 받은 대화만).
    fn files_target(&self, conv_id: i64) -> Result<(Conversation, Option<PathBuf>), BrowseError> {
        let db = self.db();
        let conv = chat::by_id(&db, conv_id)
            .map_err(|e| io_err(an_core::db::db_err(e)))?
            .ok_or(BrowseError::Off)?;
        match conv.dir {
            Dir::Shared => Err(BrowseError::Off),
            Dir::Out => Ok((conv, None)),
            Dir::In => {
                let agent = agents::by_name(&db, &conv.agent)
                    .map_err(|e| io_err(an_core::db::db_err(e)))?
                    .ok_or(BrowseError::Off)?;
                Ok((conv, Some(PathBuf::from(agent.folder))))
            }
        }
    }

    /// 보낸 대화의 상대 — 이 기능을 모르면 [`BrowseError::OldPeer`].
    async fn files_peer(&self, conv: &Conversation) -> Result<Peer, BrowseError> {
        let peer = self.paired_peer(conv.peer_id).map_err(|_| BrowseError::Off)?;
        if !self.node.knows_files(peer.id).await.map_err(io_err)? {
            return Err(BrowseError::OldPeer);
        }
        Ok(peer)
    }

    async fn ask(&self, peer: &Peer, req: &Request) -> Result<Response, BrowseError> {
        let to = addr(peer).map_err(io_err)?;
        let (resp, _) = self.node.send(to, Some(peer.spki.clone()), req).await.map_err(io_err)?;
        match resp {
            Response::Error { code } => Err(remote_error(an_net::proto::clean_code(&code))),
            other => Ok(other),
        }
    }

    /// 대화 에이전트 폴더의 목록 — 폴더 먼저 · 이름순, 1,000개까지(`more` = 잘림).
    pub async fn conv_files(&self, conv_id: i64, path: &str) -> Result<browse::Listing, BrowseError> {
        let (conv, folder) = self.files_target(conv_id)?;
        if let Some(folder) = folder {
            return browse::list(&folder, path);
        }
        let _one = remote_gate().lock().await;
        let peer = self.files_peer(&conv).await?;
        let mut entries = Vec::new();
        let mut more = false;
        let mut from = 0u32;
        // 정상 상대는 페이지마다 수십 개(이름 255자도 한 프레임에 여럿) — 페이지 수 상한 [`MAX_PAGES`].
        for _ in 0..MAX_PAGES {
            let req = Request::Files { conv: conv.uuid.clone(), agent: conv.agent.clone(), path: path.into(), from };
            let Response::Files { entries: page, next, more: m } = self.ask(&peer, &req).await? else {
                return Err(BrowseError::Io(io::Error::other("목록 답이 아니다")));
            };
            more |= m;
            // 빈 페이지에 `next` 를 다는 상대(정상 상대는 페이지마다 1개 이상) — 이어 묻지 않는다.
            let empty = page.is_empty();
            entries.extend(page.into_iter().filter(|e| remote_name_ok(&e.name)).map(|e| {
                browse::Entry { size: if e.dir { 0 } else { e.size }, name: e.name, dir: e.dir }
            }));
            if empty {
                break;
            }
            match next {
                Some(n) if n > from && (n as usize) < MAX_ENTRIES && entries.len() < MAX_ENTRIES => from = n,
                _ => break,
            }
        }
        if entries.len() > MAX_ENTRIES {
            entries.truncate(MAX_ENTRIES);
            more = true;
        }
        Ok(browse::Listing { entries, more })
    }

    /// 대화 에이전트 폴더의 파일 본문 — 조각을 차례로 이어 받는다. 상대 값도 믿지 않는다: 크기 · 조각 수 · 위치 연속 · 끝 길이를 이 PC 가 본다.
    pub async fn conv_file(&self, conv_id: i64, path: &str) -> Result<FileBody, BrowseError> {
        let (conv, folder) = self.files_target(conv_id)?;
        let _one = match folder {
            Some(_) => None,
            None => Some(remote_gate().lock().await),
        };
        let peer = match folder {
            Some(_) => None,
            None => Some(self.files_peer(&conv).await?),
        };
        let mut bytes: Vec<u8> = Vec::new();
        let mut seen: Option<(u64, u64)> = None;
        for _ in 0..MAX_CHUNKS.max(1) {
            let offset = bytes.len() as u64;
            let (size, mtime, data) = match (&folder, &peer) {
                (Some(f), _) => {
                    let c = browse::read_chunk(f, path, offset, seen)?;
                    (c.size, c.mtime, c.data)
                }
                (None, Some(p)) => {
                    let req = Request::FileRead {
                        conv: conv.uuid.clone(),
                        agent: conv.agent.clone(),
                        path: path.into(),
                        offset,
                        size: seen.map(|s| s.0),
                        mtime: seen.map(|s| s.1),
                    };
                    let Response::FileChunk { size, mtime, offset: at, data } = self.ask(p, &req).await? else {
                        return Err(BrowseError::Io(io::Error::other("조각 답이 아니다")));
                    };
                    let data = decode_chunk(&data).ok_or_else(|| BrowseError::Io(io::Error::other("조각 형식 오류")))?;
                    if at != offset {
                        return Err(BrowseError::Changed);
                    }
                    (size, mtime, data)
                }
                (None, None) => unreachable!("받은 대화는 폴더, 보낸 대화는 상대"),
            };
            if size > MAX_FILE {
                return Err(BrowseError::TooLarge);
            }
            if seen.is_some_and(|s| s != (size, mtime)) {
                return Err(BrowseError::Changed);
            }
            seen = Some((size, mtime));
            if data.len() > CHUNK || offset + data.len() as u64 > size {
                return Err(BrowseError::Changed);
            }
            let empty = data.is_empty();
            bytes.extend(data);
            if bytes.len() as u64 == size {
                return Ok(FileBody { size, bytes });
            }
            if empty {
                return Err(BrowseError::Changed);
            }
        }
        Err(BrowseError::Changed)
    }

    /// 상대 요청을 받을 에이전트 · 폴더 — 그 상대와의 대화가 있으면 그 대화(받은 대화 · 열림)의 에이전트, 없으면(세션 생성 뒤 첫 글 전) 요청한
    /// 에이전트. 어느 쪽이든 폴더 보기를 허용한 에이전트만. 나간 · 지운 대화는 처리기 앞(`handle` 의 `left`)에서 이미 거절된다.
    /// 거절 원인은 이 PC 로그에 info 한 줄(상대에게는 고정 코드만).
    fn inbound_folder(&self, peer: &Peer, uuid: &str, asked: &str) -> Result<(String, PathBuf), BrowseError> {
        let db = self.db();
        let off = |why: &str| {
            log::info!("폴더 보기 거절: {} · {why}", peer.name);
            BrowseError::Off
        };
        let conv = chat::find(&db, uuid, peer.id).map_err(|e| io_err(an_core::db::db_err(e)))?;
        let name = match &conv {
            Some(c) if c.dir == Dir::In && !c.closed() => c.agent.clone(),
            Some(_) => return Err(off("받은 대화가 아님(보낸 대화 · 공유 사본 · 닫힘)")),
            None if asked.trim().is_empty() => return Err(off("대화 없음 · 에이전트 이름 없음")),
            None => asked.to_string(),
        };
        let agent = agents::by_name(&db, &name).map_err(|e| io_err(an_core::db::db_err(e)))?;
        match agent {
            None => Err(off("없는 에이전트")),
            Some(a) if !a.browse => Err(off(&format!("{} — 폴더 보기 허용 꺼짐", a.name))),
            Some(a) => Ok((a.name, PathBuf::from(a.folder))),
        }
    }

    /// `Request::Files` — 목록 한 페이지(직렬화 크기가 [`PAGE_BUDGET`] 아래).
    pub(super) fn inbound_files(&self, peer: &Peer, conv: String, asked: String, path: String, from: u32) -> Response {
        let (agent, folder) = match self.inbound_folder(peer, &conv, &asked) {
            Ok(t) => t,
            Err(e) => return refuse(peer, &e),
        };
        let listing = match browse::list(&folder, &path) {
            Ok(l) => l,
            Err(e) => return refuse(peer, &e),
        };
        log::info!("폴더 보기 목록: {} · {agent} · /{path} (from {from})", peer.name);
        let mut used = 128;
        let mut entries = Vec::new();
        let mut next = None;
        for (i, e) in listing.entries.into_iter().enumerate().skip(from as usize) {
            let item = FileEntry { name: e.name, dir: e.dir, size: e.size };
            let n = serde_json::to_vec(&item).map_or(usize::MAX, |b| b.len() + 1);
            if used + n > PAGE_BUDGET && !entries.is_empty() {
                next = u32::try_from(i).ok();
                break;
            }
            used += n;
            entries.push(item);
        }
        Response::Files { entries, next, more: listing.more }
    }

    /// `Request::FileRead` — 조각 하나.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn inbound_file_read(&self, peer: &Peer, conv: String, asked: String, path: String, offset: u64, expect: Option<(u64, u64)>) -> Response {
        let (agent, folder) = match self.inbound_folder(peer, &conv, &asked) {
            Ok(t) => t,
            Err(e) => return refuse(peer, &e),
        };
        // 첫 조각이 아니면 앞 조각의 크기 · 수정 시각이 있어야 한다 — 기록되는 첫 조각을 건너뛰고 읽지 못하게.
        if offset > 0 && expect.is_none() {
            return refuse(peer, &BrowseError::Changed);
        }
        match browse::read_chunk(&folder, &path, offset, expect) {
            Ok(c) => {
                if offset == 0 {
                    log::info!("폴더 보기 파일: {} · {agent} · /{path}", peer.name);
                }
                Response::FileChunk { size: c.size, mtime: c.mtime, offset: c.offset, data: encode_chunk(&c.data) }
            }
            Err(e) => refuse(peer, &e),
        }
    }
}

/// 거절 — 상대에게는 고정 코드만, 이 PC 로그(info)에는 코드(대화 · 에이전트 조건의 원인은 [`Chat::inbound_folder`] 가 앞 줄에).
fn refuse(peer: &Peer, e: &BrowseError) -> Response {
    log::info!("폴더 보기 거절: {} · {e}", peer.name);
    Response::error(e.code())
}
