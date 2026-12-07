//! 레일 폴더(화면 이름 '필터') — 이 PC 에만 있는 상대 · 그룹 **타일** 보기 묶음(D37 그룹 = 대화 묶음과 다르다). 한 타일은 한 폴더에만(소속 표의 키),
//! 폴더 안 폴더 없음. 상대 PC 에 알리지 않는다. 외래 키를 켜지 않는 DB 라 폴더 · 상대 · 그룹을 지울 때 소속도 함께 지운다.
use rusqlite::{Connection, OptionalExtension, params};

/// 폴더에 넣을 수 있는 타일 종류.
pub const KINDS: [&str; 2] = ["peer", "group"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folder {
    pub id: i64,
    pub name: String,
    pub pos: i64,
    /// 레일에서 펼침(이 PC 에 기억).
    pub open: bool,
    /// 아이콘 바탕색 — [`crate::agents::ICON_COLORS`] 중 하나(처음 `white`).
    pub color: String,
    /// 든 타일 — (종류, id), 종류 · id 순.
    pub items: Vec<(String, i64)>,
}

/// 이름 — [`crate::groups::clean_name`] 과 같은 규칙(1 ~ 40자 · 제어 문자 없음), 문구만 필터.
pub fn clean_name(name: &str) -> Result<String, String> {
    crate::groups::clean_name(name).map_err(|_| format!("필터 이름은 1 ~ {}자, 제어 문자 없이", crate::groups::NAME_CHARS))
}

/// 레일 순서(자리, 같으면 id).
pub fn list(conn: &Connection) -> rusqlite::Result<Vec<Folder>> {
    let mut folders: Vec<Folder> = conn
        .prepare("SELECT id, name, pos, open, color FROM rail_folders ORDER BY pos, id")?
        .query_map([], |r| Ok(Folder { id: r.get(0)?, name: r.get(1)?, pos: r.get(2)?, open: r.get(3)?, color: r.get(4)?, items: Vec::new() }))?
        .collect::<rusqlite::Result<_>>()?;
    let mut q = conn.prepare("SELECT folder_id, kind, item_id FROM rail_folder_items ORDER BY kind, item_id")?;
    for r in q.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?)))? {
        let (folder, kind, item) = r?;
        if let Some(f) = folders.iter_mut().find(|f| f.id == folder) {
            f.items.push((kind, item));
        }
    }
    Ok(folders)
}

pub fn by_id(conn: &Connection, id: i64) -> rusqlite::Result<Option<Folder>> {
    Ok(list(conn)?.into_iter().find(|f| f.id == id))
}

/// 같은 이름(글자 그대로)의 폴더가 있나 — `except` 는 빼고(이름 바꾸기).
pub fn name_taken(conn: &Connection, name: &str, except: Option<i64>) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT 1 FROM rail_folders WHERE name = ?1 AND (?2 IS NULL OR id <> ?2)",
        params![name, except],
        |_| Ok(()),
    )
    .optional()
    .map(|o| o.is_some())
}

/// 새 폴더는 폴더 묶음 끝에, 펼친 채 · 흰색. 이름은 [`clean_name`] 을 거친 값.
pub fn add(conn: &Connection, name: &str) -> rusqlite::Result<Folder> {
    conn.execute(
        "INSERT INTO rail_folders (name, pos, open, color) VALUES (?1, (SELECT coalesce(max(pos), -1) + 1 FROM rail_folders), 1, 'white')",
        [name],
    )?;
    by_id(conn, conn.last_insert_rowid()).map(|f| f.expect("방금 쓴 폴더"))
}

/// 없는 폴더면 `false`.
pub fn rename(conn: &Connection, id: i64, name: &str) -> rusqlite::Result<bool> {
    Ok(conn.execute("UPDATE rail_folders SET name = ?2 WHERE id = ?1", params![id, name])? == 1)
}

/// 아이콘 색 — 값 검사는 부르는 쪽([`crate::run_opts::clean_tile_color`]). 없는 폴더면 `false`.
pub fn set_color(conn: &Connection, id: i64, color: &str) -> rusqlite::Result<bool> {
    Ok(conn.execute("UPDATE rail_folders SET color = ?2 WHERE id = ?1", params![id, color])? == 1)
}

/// 펼침 · 접힘. 없는 폴더면 `false`.
pub fn set_open(conn: &Connection, id: i64, open: bool) -> rusqlite::Result<bool> {
    Ok(conn.execute("UPDATE rail_folders SET open = ?2 WHERE id = ?1", params![id, open])? == 1)
}

/// 폴더와 그 소속을 지운다 — 든 타일은 원래 묶음으로 돌아간다. 없는 폴더면 `false`.
pub fn remove(conn: &Connection, id: i64) -> rusqlite::Result<bool> {
    let tx = crate::db::write_tx(conn)?;
    tx.execute("DELETE FROM rail_folder_items WHERE folder_id = ?1", [id])?;
    let gone = tx.execute("DELETE FROM rail_folders WHERE id = ?1", [id])? == 1;
    tx.commit()?;
    Ok(gone)
}

/// 타일 하나를 폴더에 넣거나(`Some` — 다른 폴더에 있었으면 옮김) 뺀다(`None`). 모르는 종류 · 없는 타일 · 없는 폴더면 `Err(문구)`.
pub fn put(conn: &Connection, kind: &str, item: i64, folder: Option<i64>) -> rusqlite::Result<Result<(), String>> {
    let table = match kind {
        "peer" => "peers",
        "group" => "groups",
        _ => return Ok(Err(format!("kind 는 {}", KINDS.join(" · ")))),
    };
    let tx = crate::db::write_tx(conn)?;
    if !tx.prepare(&format!("SELECT 1 FROM {table} WHERE id = ?1"))?.exists([item])? {
        return Ok(Err(format!("없는 {kind} {item}")));
    }
    match folder {
        Some(f) => {
            if !tx.prepare("SELECT 1 FROM rail_folders WHERE id = ?1")?.exists([f])? {
                return Ok(Err(format!("없는 필터 {f}")));
            }
            tx.execute(
                "INSERT INTO rail_folder_items (kind, item_id, folder_id) VALUES (?1, ?2, ?3)
                 ON CONFLICT (kind, item_id) DO UPDATE SET folder_id = excluded.folder_id",
                params![kind, item, f],
            )?;
        }
        None => {
            tx.execute("DELETE FROM rail_folder_items WHERE kind = ?1 AND item_id = ?2", params![kind, item])?;
        }
    }
    tx.commit()?;
    Ok(Ok(()))
}

/// 상대 · 그룹을 지울 때 — 그 타일의 소속만 지운다(폴더는 남는다).
pub fn forget(conn: &Connection, kind: &str, item: i64) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM rail_folder_items WHERE kind = ?1 AND item_id = ?2", params![kind, item])?;
    Ok(())
}
