//! 에이전트 폴더 보기 — 작업 폴더 안 목록 · 파일 조각 읽기. 원격 요청(상대가 경로를 준다)과 이 PC 화면이 같은 규칙을 쓴다.
//!
//! 경로는 문자열로 검사하지 않고 **해석**한다: `/` 로 나눈 성분마다 부모 폴더를 읽은 이름과 글자 그대로 같은 것만 따라간다(`..` · 끝 점 · 끝 공백 ·
//! 8.3 짧은 이름 · 대체 스트림 · 장치 이름이 맞지 않아 걸린다). 단계마다 링크(symlink · junction)면 거절하고, 끝에서 정규화한 경로가 폴더 아래인지 한 번 더 본다.
//! 밖 · 숨김 · 없음 · 링크는 한 오류([`BrowseError::Denied`])로 — 있는지 알리는 신호가 되지 않게. 원인은 부르는 쪽이 이 PC 로그에만 남긴다.
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// 폴더 하나에서 보여 주는 항목 수 상한(폴더 먼저 · 이름순으로 자른 앞부분).
pub const MAX_ENTRIES: usize = 1000;
/// 볼 수 있는 파일 크기 상한(바이트).
pub const MAX_FILE: u64 = 1024 * 1024;
/// 조각 하나의 원본 크기(바이트) — base64 로 실어도 피어 프레임 64 KiB 안에 든다.
pub const CHUNK: usize = 32 * 1024;
/// 한 파일의 조각 수 상한 — [`MAX_FILE`] / [`CHUNK`].
pub const MAX_CHUNKS: usize = (MAX_FILE as usize).div_ceil(CHUNK);

#[derive(Debug)]
pub enum BrowseError {
    /// 보기를 허용하지 않음 · 폴더를 쓸 수 없음.
    Off,
    /// 밖 · 숨김 · 없음 · 링크 · 형식이 틀린 경로 — 모두 같은 답.
    Denied,
    /// 파일이 [`MAX_FILE`] 보다 크다.
    TooLarge,
    /// 앞 조각 뒤 파일 크기 · 수정 시각이 바뀌었다.
    Changed,
    /// 상대 앱이 이 기능을 모르는 버전.
    OldPeer,
    Io(io::Error),
}

impl BrowseError {
    /// 상대 · 화면에 주는 고정 코드.
    pub fn code(&self) -> &'static str {
        match self {
            BrowseError::Off => "files_off",
            BrowseError::Denied => "files_denied",
            BrowseError::TooLarge => "too_large",
            BrowseError::Changed => "changed",
            BrowseError::OldPeer => "old_peer",
            BrowseError::Io(_) => "retry",
        }
    }
}

impl std::fmt::Display for BrowseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BrowseError::Io(e) => write!(f, "{}: {e}", self.code()),
            _ => f.write_str(self.code()),
        }
    }
}

impl std::error::Error for BrowseError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub dir: bool,
    /// 파일 크기(폴더는 0).
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing {
    /// 폴더 먼저 · 이름순(대소문자 무시), [`MAX_ENTRIES`] 까지.
    pub entries: Vec<Entry>,
    /// 잘린 항목이 있다.
    pub more: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    /// 파일 크기.
    pub size: u64,
    /// 수정 시각(유닉스 ns) — 다음 조각 요청에 실어 바뀜을 잡는다.
    pub mtime: u64,
    pub offset: u64,
    pub data: Vec<u8>,
}

/// 목록에서 빼고 경로에 있으면 거절하는 이름 — `.git` · 비밀 의심 이름(대소문자 무시).
pub fn hidden(name: &str) -> bool {
    let n = name.to_lowercase();
    const EXACT: [&str; 4] = [".git", ".env", ".npmrc", ".pypirc"];
    const SUFFIX: [&str; 4] = [".pem", ".key", ".pfx", ".p12"];
    const PREFIX: [&str; 5] = [".env.", "id_rsa", "id_ed25519", "credentials", "secrets"];
    EXACT.contains(&n.as_str())
        || SUFFIX.iter().any(|s| n.ends_with(s))
        || PREFIX.iter().any(|p| n.starts_with(p))
}

/// 경로 성분으로 쓸 수 있는 이름인가 — 빈 이름 · `.` · `..` · 구분자 · 드라이브 · 대체 스트림 · 제어 문자는 아니다.
pub fn plain_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.chars().any(|c| matches!(c, '/' | '\\' | ':') || c.is_control())
}

/// 작업 폴더를 정규화한다 — 없거나 폴더가 아니거나 에이전트 폴더로 쓸 수 없는 곳(데이터 루트 · 네트워크 경로)이면 [`BrowseError::Off`].
fn root_of(folder: &Path) -> Result<PathBuf, BrowseError> {
    if crate::paths::agent_folder_problem(folder).is_some() {
        return Err(BrowseError::Off);
    }
    let root = fs::canonicalize(folder).map_err(|_| BrowseError::Off)?;
    if !root.is_dir() {
        return Err(BrowseError::Off);
    }
    Ok(root)
}

/// `rel`(작업 폴더 기준, `/` 구분 — 빈 문자열 = 폴더 자신)을 해석한 실제 경로.
pub fn resolve(folder: &Path, rel: &str) -> Result<PathBuf, BrowseError> {
    let root = root_of(folder)?;
    if rel.is_empty() {
        return Ok(root);
    }
    let mut cur = root.clone();
    for part in rel.split('/') {
        if !plain_name(part) || hidden(part) {
            return Err(BrowseError::Denied);
        }
        let found = fs::read_dir(&cur)
            .map_err(|_| BrowseError::Denied)?
            .filter_map(Result::ok)
            .find(|e| e.file_name().to_str() == Some(part))
            .ok_or(BrowseError::Denied)?;
        let next = found.path();
        let meta = fs::symlink_metadata(&next).map_err(|_| BrowseError::Denied)?;
        if meta.file_type().is_symlink() || reparse(&meta) {
            return Err(BrowseError::Denied);
        }
        cur = next;
    }
    let real = fs::canonicalize(&cur).map_err(|_| BrowseError::Denied)?;
    if !real.starts_with(&root) || real == root {
        return Err(BrowseError::Denied);
    }
    Ok(real)
}

/// Windows 이름 대리 reparse point(junction · symlink) — `is_symlink` 가 놓치는 경우까지. 클라우드 자리 표시(OneDrive)는 이름 대리가 아니라 통과.
#[cfg(windows)]
fn reparse(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 && meta.file_type().is_symlink()
}

#[cfg(not(windows))]
fn reparse(_meta: &fs::Metadata) -> bool {
    false
}

/// 폴더 목록 — 숨김 · 링크 · 경로로 부를 수 없는 이름(UTF-8 아님 · 구분자)은 빠진다.
pub fn list(folder: &Path, rel: &str) -> Result<Listing, BrowseError> {
    let dir = resolve(folder, rel)?;
    if !dir.is_dir() {
        return Err(BrowseError::Denied);
    }
    let mut entries = Vec::new();
    for e in fs::read_dir(&dir).map_err(BrowseError::Io)? {
        let Ok(e) = e else { continue };
        let Some(name) = e.file_name().to_str().map(str::to_owned) else { continue };
        if !plain_name(&name) || hidden(&name) {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(e.path()) else { continue };
        if meta.file_type().is_symlink() || reparse(&meta) {
            continue;
        }
        let is_dir = meta.is_dir();
        entries.push(Entry { name, dir: is_dir, size: if is_dir { 0 } else { meta.len() } });
    }
    entries.sort_by(|a, b| {
        b.dir
            .cmp(&a.dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
    });
    let more = entries.len() > MAX_ENTRIES;
    entries.truncate(MAX_ENTRIES);
    Ok(Listing { entries, more })
}

/// 파일 조각 — `offset` 부터 [`CHUNK`] 바이트까지. `expect` = 앞 조각의 (크기, 수정 시각) — 다르면 [`BrowseError::Changed`].
pub fn read_chunk(folder: &Path, rel: &str, offset: u64, expect: Option<(u64, u64)>) -> Result<Chunk, BrowseError> {
    let path = resolve(folder, rel)?;
    let meta = fs::metadata(&path).map_err(|_| BrowseError::Denied)?;
    if !meta.is_file() {
        return Err(BrowseError::Denied);
    }
    let size = meta.len();
    if size > MAX_FILE {
        return Err(BrowseError::TooLarge);
    }
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX));
    if expect.is_some_and(|e| e != (size, mtime)) || offset > size {
        return Err(BrowseError::Changed);
    }
    let mut f = File::open(&path).map_err(BrowseError::Io)?;
    f.seek(SeekFrom::Start(offset)).map_err(BrowseError::Io)?;
    let mut data = Vec::with_capacity(CHUNK.min((size - offset) as usize));
    f.take(CHUNK as u64).read_to_end(&mut data).map_err(BrowseError::Io)?;
    Ok(Chunk { size, mtime, offset, data })
}
