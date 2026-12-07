//! 에이전트 프로필(D21) — 이 PC 사용자가 등록한 것만 원격이 부를 수 있다.
use rusqlite::{Connection, OptionalExtension, Row, params};

/// 모든 실행의 도구 — 탐색(읽기 전용) 전부, 프로필마다 고르지 않는다. claude 에 실재하는 이름만(`LS` · `NotebookRead` 는 2.1.308 에 없다,
/// `crates/agent/tests/tools_canary.rs` 가 실제 도구 목록과 대조한다)(D31: 원격 요청은 문의 응답, 수신 PC 작업에 개입 · 편집 · 삭제 금지).
pub const READ_ONLY_TOOLS: [&str; 3] = ["Read", "Grep", "Glob"];

/// Claude 실행에 미리 허용하는 읽기 도구 — 탐색 · 웹 읽기. 그 밖은 그 PC 사용자 settings 의 허용 규칙(로컬과 같음).
pub const WEB_TOOLS: [&str; 2] = ["WebFetch", "WebSearch"];

/// Claude 실행에서 늘 막는 편집 도구 — 사용자 settings 가 허용해도 거부.
pub const EDIT_TOOLS: [&str; 3] = ["Edit", "Write", "NotebookEdit"];

/// 셸 명령 실행 허용을 켠 프로필의 실행에 더하는 도구 — Windows 는 Git Bash 가 없으면 PowerShell 도구를 쓰므로 둘 다, 그 밖은 `Bash` 만.
#[cfg(windows)]
pub const SHELL_TOOLS: &[&str] = &["Bash", "PowerShell"];
#[cfg(not(windows))]
pub const SHELL_TOOLS: &[&str] = &["Bash"];

/// 실행 도구 — 등록 때 하나 고르고 바꾸지 않는다. 첫 값 = 스키마 27 이전에 등록된 행.
pub const ENGINES: [&str; 2] = ["claude", "codex"];
pub const CODEX: &str = "codex";

/// 아이콘 색 — 웹UI 타일 색 토큰 열쇠(클래스 이름 그대로), 첫 값이 기본. 아이콘 바탕 색 — 이 PC 화면에만 쓴다(색은 상대 PC 에 보내지 않는다).
/// 끝 값 `white` = 투명 바탕(색 면 없음 · 선은 본문 색) — 새 에이전트 · 상대 · 그룹 · 필터의 처음 색(스키마 29 의 있던 행 무작위 색([`crate::run_opts::TILE_COLOR_RANDOM`])에는 없다).
pub const ICON_COLORS: [&str; 7] = ["agent-tile", "peer-1", "peer-2", "peer-3", "peer-4", "peer-5", "white"];

/// 아이콘 — 실행 파일에 든 AI 캐릭터 그림(생성 이미지 128px — `crates/app/web/agent-icons/{열쇠}.png`, 출처 `NOTICE.txt`)의 열쇠.
/// 열쇠만 상대 PC 에 보내고(에이전트 목록 답) 그림은 각 PC 의 같은 세트를 쓴다. 빈 문자열 · 모르는 열쇠(옛 동물 열쇠 포함) = 로봇.
pub const ICONS: [&str; 16] = [
    "ai_01", "ai_02", "ai_03", "ai_04", "ai_05", "ai_06", "ai_07", "ai_08", "ai_09", "ai_10", "ai_11", "ai_12", "ai_13", "ai_14", "ai_15", "ai_16",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    pub id: i64,
    pub name: String,
    /// 에이전트 실행(`claude -p` · `codex exec`) 폴더 — 원격으로 나갈 수 있는 범위.
    pub folder: String,
    /// 추가 지시문(`--append-system-prompt`), 비면 없음.
    pub prompt: String,
    /// 사용자가 붙인 그룹 이름(없으면 `None`).
    pub group: Option<String>,
    /// 상위 한 단계 읽기 허용 — 참이면 실행이 바로 위 폴더도 `--add-dir` 로 연다([`crate::paths::parent_read_dir`] 가 막는 곳이면 폴더만).
    pub parent_read: bool,
    /// 셸 명령 실행 허용 — 참이면 실행 도구에 [`SHELL_TOOLS`] 를 더한다(셸에는 폴더 제한이 없다).
    pub shell: bool,
    /// 아이콘 색 — [`ICON_COLORS`] 중 하나. 실행에 닿지 않는다.
    pub color: String,
    /// 아이콘 — [`ICONS`] 중 하나(빈 문자열 = 로봇). 실행에 닿지 않는다.
    pub icon: String,
    /// 실행 도구 — [`ENGINES`] 중 하나, 등록 뒤 바꾸지 않는다.
    pub engine: String,
    /// Codex 실행에 `--skip-git-repo-check`(기본 켬). Claude 에이전트는 쓰지 않는다. 실행에만 닿아 세대 · 세션은 그대로.
    pub skip_git: bool,
    /// 폴더 보기 허용 — 참이면 페어링한 상대가 그 상대와의 받은 대화에서 작업 폴더 목록 · 파일을 읽을 수 있다([`crate::browse`]). 실행에 닿지 않는다.
    pub browse: bool,
    /// 세대 — 등록 · 폴더 · 상위 읽기 · 셸 변경 때마다 새 값(다시 쓰지 않는다). 끝난 실행은 지금 세대가 실행 때와 같을 때만 세션을 남긴다.
    pub uid: String,
}

const COLS: &str = "id, name, folder, prompt, grp, coalesce(uid, ''), parent_read, shell, color, engine, skip_git, icon, browse";

fn row(r: &Row) -> rusqlite::Result<Agent> {
    Ok(Agent {
        id: r.get(0)?,
        name: r.get(1)?,
        folder: r.get(2)?,
        prompt: r.get(3)?,
        group: r.get(4)?,
        uid: r.get(5)?,
        parent_read: r.get(6)?,
        shell: r.get(7)?,
        color: r.get(8)?,
        engine: r.get(9)?,
        skip_git: r.get(10)?,
        icon: r.get(11)?,
        browse: r.get(12)?,
    })
}

/// 이름이 겹치면 오류. `agents.tools` 열은 읽지 않는다(도구는 실행기가 정한다). Claude Code · 상위 읽기 · 셸 끔 — [`add_with`].
pub fn add(conn: &Connection, name: &str, folder: &str, prompt: &str) -> rusqlite::Result<Agent> {
    add_with(conn, name, folder, prompt, false, false, ENGINES[0], true)
}

/// [`add`] 와 같으나 아이콘은 무작위([`pick_icon`]) — + 상위 한 단계 읽기 허용(`parent_read`) · 셸 명령 실행 허용(`shell`) · 실행 도구(`engine` — 값 검사는 부르는 쪽) · Codex Git 확인 건너뜀(`skip_git`).
#[allow(clippy::too_many_arguments)]
pub fn add_with(
    conn: &Connection,
    name: &str,
    folder: &str,
    prompt: &str,
    parent_read: bool,
    shell: bool,
    engine: &str,
    skip_git: bool,
) -> rusqlite::Result<Agent> {
    conn.execute(
        "INSERT INTO agents (name, folder, tools, prompt, created_at, uid, parent_read, shell, engine, skip_git, icon, color)
         VALUES (?1, ?2, ?3, ?4, unixepoch(), lower(hex(randomblob(16))), ?5, ?6, ?7, ?8, ?9, 'white')",
        params![name, folder, READ_ONLY_TOOLS.join(","), prompt, parent_read, shell, engine, skip_git, pick_icon(conn)?],
    )?;
    by_name(conn, name).map(|a| a.expect("방금 쓴 프로필"))
}

pub fn by_name(conn: &Connection, name: &str) -> rusqlite::Result<Option<Agent>> {
    conn.query_row(
        &format!("SELECT {COLS} FROM agents WHERE name = ?1"),
        [name],
        row,
    )
    .optional()
}

pub fn list(conn: &Connection) -> rusqlite::Result<Vec<Agent>> {
    conn.prepare(&format!("SELECT {COLS} FROM agents ORDER BY id"))?
        .query_map([], row)?
        .collect()
}

/// 폴더 · 추가 지시 · 그룹 · 상위 읽기 · 셸을 바꾼다 — 이름은 바꾸지 않는다(대화 · 상대 PC 가 이름으로 부른다). 없는 id 면 `None`.
/// 폴더 · 상위 읽기 · 셸이 바뀌면 새 세대(`uid`)로 하고 이 에이전트가 이어 가던 세션(받은 대화 · 내가 연 자동 왕복 · 멘션)을 비운다 — Claude Code 세션은 폴더에
/// 묶여 있어 새 폴더에서 `--resume` 하면 찾지 못한다 · 상위 읽기 · 셸을 끈 뒤 위 폴더 내용 · 셸 출력이 든 세션 · 요약을 잇지 않게. 다음 실행은 새 세션.
pub fn update(
    conn: &Connection,
    id: i64,
    folder: &str,
    prompt: &str,
    group: Option<&str>,
    parent_read: bool,
    shell: bool,
) -> rusqlite::Result<Option<Agent>> {
    let tx = crate::db::write_tx(conn)?;
    let Some(now) = by_id(&tx, id)? else {
        return Ok(None);
    };
    tx.execute(
        "UPDATE agents SET folder = ?2, prompt = ?3, grp = ?4, parent_read = ?5, shell = ?6 WHERE id = ?1",
        params![id, folder, prompt, group, parent_read, shell],
    )?;
    if now.folder != folder || now.parent_read != parent_read || now.shell != shell {
        tx.execute(
            "UPDATE agents SET uid = lower(hex(randomblob(16))) WHERE id = ?1",
            [id],
        )?;
        forget_sessions(&tx, &now.name)?;
    }
    tx.commit()?;
    by_id(conn, id)
}

/// 이 이름의 에이전트가 이어 가던 Claude 세션을 비운다 — 받은 대화 · 내가 연 자동 왕복 · 멘션(`agent_sessions`). 다음 실행은 새 세션.
pub fn forget_sessions(conn: &Connection, name: &str) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE conversations SET session = NULL
         WHERE (dir = 'in' AND agent = ?1) OR (dir = 'out' AND relay_agent = ?1)",
        [name],
    )?;
    conn.execute("DELETE FROM agent_sessions WHERE agent = ?1", [name])?;
    // 압축 요약도 — 옛 폴더의 사실을 새 세대 첫 실행에 넣지 않게.
    conn.execute(
        "DELETE FROM ctx_seeds WHERE agent = ?1 OR (agent = '' AND conversation_id IN
           (SELECT id FROM conversations WHERE (dir = 'in' AND agent = ?1) OR (dir = 'out' AND relay_agent = ?1)))",
        [name],
    )?;
    Ok(())
}

/// Codex Git 확인 건너뜀만 바꾼다 — 실행 인자만 바뀌어 세대 · 세션은 그대로.
pub fn set_skip_git(conn: &Connection, id: i64, on: bool) -> rusqlite::Result<()> {
    conn.execute("UPDATE agents SET skip_git = ?2 WHERE id = ?1", params![id, on])?;
    Ok(())
}

/// 폴더 보기 허용만 바꾼다 — 실행에 닿지 않아 세대 · 세션은 그대로.
pub fn set_browse(conn: &Connection, id: i64, on: bool) -> rusqlite::Result<()> {
    conn.execute("UPDATE agents SET browse = ?2 WHERE id = ?1", params![id, on])?;
    Ok(())
}

/// 아이콘 색만 바꾼다 — 실행에 닿지 않아 세대 · 세션은 그대로. 값 검사는 부르는 쪽([`ICON_COLORS`]).
pub fn set_color(conn: &Connection, id: i64, color: &str) -> rusqlite::Result<()> {
    conn.execute("UPDATE agents SET color = ?2 WHERE id = ?1", params![id, color])?;
    Ok(())
}

/// 상대 PC 가 보낸 아이콘 열쇠 — 이름과 길이가 다르면 전부 빈 문자열, [`ICONS`] 밖 열쇠는 그 칸만 빈 문자열(원격 값은 신뢰하지 않는 입력).
pub fn clean_remote_icons(names: &[String], icons: &[String]) -> Vec<String> {
    if icons.len() != names.len() {
        return vec![String::new(); names.len()];
    }
    icons.iter().map(|i| if ICONS.contains(&i.as_str()) { i.clone() } else { String::new() }).collect()
}

/// 아이콘만 바꾼다 — 실행에 닿지 않아 세대 · 세션은 그대로. 값 검사는 부르는 쪽([`ICONS`]).
pub fn set_icon(conn: &Connection, id: i64, icon: &str) -> rusqlite::Result<()> {
    conn.execute("UPDATE agents SET icon = ?2 WHERE id = ?1", params![id, icon])?;
    Ok(())
}

/// 지금 가장 적게 쓰인 아이콘들 가운데 무작위 하나 — 세트 크기까지는 에이전트끼리 겹치지 않고, 다 쓰면 한 바퀴 더.
pub fn pick_icon(conn: &Connection) -> rusqlite::Result<String> {
    let mut used = [0i64; ICONS.len()];
    let mut q = conn.prepare("SELECT icon, count(*) FROM agents GROUP BY icon")?;
    for r in q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))? {
        let (icon, n) = r?;
        if let Some(i) = ICONS.iter().position(|k| *k == icon) {
            used[i] = n;
        }
    }
    let least = used.iter().copied().min().unwrap_or(0);
    let free: Vec<&str> = ICONS.iter().zip(used).filter(|(_, n)| *n == least).map(|(k, _)| *k).collect();
    let i: i64 = conn.query_row("SELECT abs(random() % ?1)", [free.len() as i64], |r| r.get(0))?;
    Ok(free[i as usize].to_string())
}

pub fn by_id(conn: &Connection, id: i64) -> rusqlite::Result<Option<Agent>> {
    conn.query_row(
        &format!("SELECT {COLS} FROM agents WHERE id = ?1"),
        [id],
        row,
    )
    .optional()
}

/// 지운다 — 그 에이전트의 세션도 비운다(같은 이름을 다른 폴더로 다시 등록해도 옛 세션을 `--resume` 하지 않게).
pub fn remove(conn: &Connection, id: i64) -> rusqlite::Result<bool> {
    let tx = crate::db::write_tx(conn)?;
    let Some(gone) = by_id(&tx, id)? else {
        return Ok(false);
    };
    tx.execute("DELETE FROM agents WHERE id = ?1", [id])?;
    forget_sessions(&tx, &gone.name)?;
    tx.commit()?;
    Ok(true)
}
