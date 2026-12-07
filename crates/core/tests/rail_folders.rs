use an_core::{db, groups, peers, rail_folders};

fn conn(tag: &str) -> db::Connection {
    let p = std::env::temp_dir().join(format!("an-core-rf-{tag}-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&p);
    db::open(&p).unwrap()
}

fn peer(c: &db::Connection, name: &str) -> i64 {
    c.execute(
        "INSERT INTO peers (spki, name, host, addr, my_ok, their_ok, created_at) VALUES (?1, ?2, 'h', '127.0.0.1:1', 1, 1, 0)",
        rusqlite::params![name.as_bytes(), name],
    )
    .unwrap();
    c.last_insert_rowid()
}

fn items(c: &db::Connection, id: i64) -> Vec<(String, i64)> {
    rail_folders::by_id(c, id).unwrap().unwrap().items
}

#[test]
fn name_rules_boundary() {
    assert!(rail_folders::clean_name("").is_err());
    assert!(rail_folders::clean_name("   ").is_err());
    assert_eq!(rail_folders::clean_name(" 서버 작업 ").unwrap(), "서버 작업");
    assert!(rail_folders::clean_name("가").is_ok());
    assert!(rail_folders::clean_name(&"가".repeat(40)).is_ok());
    assert!(rail_folders::clean_name(&"가".repeat(41)).is_err());
    assert!(rail_folders::clean_name("a\u{7}b").is_err());
    let e = rail_folders::clean_name("").unwrap_err();
    assert!(e.contains("필터 이름"), "{e}");
}

#[test]
fn add_rename_open_remove_and_order() {
    let c = conn("crud");
    let a = rail_folders::add(&c, "서버 작업").unwrap();
    let b = rail_folders::add(&c, "기획").unwrap();
    assert!(a.open, "새 폴더는 펼친 채");
    assert_eq!((a.pos, b.pos), (0, 1));
    assert!(rail_folders::name_taken(&c, "서버 작업", None).unwrap());
    assert!(!rail_folders::name_taken(&c, "서버 작업", Some(a.id)).unwrap());
    assert!(rail_folders::add(&c, "기획").is_err(), "같은 이름 금지(UNIQUE)");
    assert!(rail_folders::rename(&c, a.id, "서버").unwrap());
    assert!(rail_folders::set_open(&c, a.id, false).unwrap());
    let got = rail_folders::by_id(&c, a.id).unwrap().unwrap();
    assert_eq!((got.name.as_str(), got.open), ("서버", false));
    assert_eq!(groups::reorder(&c, groups::Order::RailFolders, &[b.id, a.id]).unwrap(), Ok(()));
    let names: Vec<String> = rail_folders::list(&c).unwrap().into_iter().map(|f| f.name).collect();
    assert_eq!(names, ["기획", "서버"]);
    assert!(rail_folders::remove(&c, a.id).unwrap());
    assert!(!rail_folders::remove(&c, a.id).unwrap());
    assert!(!rail_folders::rename(&c, 999, "x").unwrap());
}

/// 한 타일 한 폴더 — 다른 폴더에 넣으면 옮겨진다, 빼기, 모르는 종류 · 없는 타일 · 없는 폴더 거절.
#[test]
fn put_moves_and_rejects() {
    let c = conn("put");
    let p1 = peer(&c, "p1");
    let g = groups::add(&c, "묶음").unwrap();
    let a = rail_folders::add(&c, "A").unwrap();
    let b = rail_folders::add(&c, "B").unwrap();
    assert_eq!(rail_folders::put(&c, "peer", p1, Some(a.id)).unwrap(), Ok(()));
    assert_eq!(rail_folders::put(&c, "group", g.id, Some(a.id)).unwrap(), Ok(()));
    assert_eq!(items(&c, a.id), [("group".to_string(), g.id), ("peer".to_string(), p1)]);
    assert_eq!(rail_folders::put(&c, "peer", p1, Some(b.id)).unwrap(), Ok(()));
    assert_eq!(items(&c, a.id), [("group".to_string(), g.id)]);
    assert_eq!(items(&c, b.id), [("peer".to_string(), p1)]);
    assert_eq!(rail_folders::put(&c, "peer", p1, None).unwrap(), Ok(()));
    assert!(items(&c, b.id).is_empty());
    assert!(rail_folders::put(&c, "me", 0, Some(a.id)).unwrap().is_err(), "'나' 는 종류가 아니다");
    assert!(rail_folders::put(&c, "peer", 999, Some(a.id)).unwrap().is_err());
    assert!(rail_folders::put(&c, "group", 999, Some(a.id)).unwrap().is_err());
    assert!(rail_folders::put(&c, "peer", p1, Some(999)).unwrap().is_err());
}

/// 상대 · 그룹 · 폴더를 지우면 소속만 지워진다(폴더 · 다른 타일 남음).
#[test]
fn removals_forget_membership() {
    let c = conn("forget");
    let p1 = peer(&c, "p1");
    let p2 = peer(&c, "p2");
    let g = groups::add(&c, "묶음").unwrap();
    let a = rail_folders::add(&c, "A").unwrap();
    for (k, id) in [("peer", p1), ("peer", p2), ("group", g.id)] {
        rail_folders::put(&c, k, id, Some(a.id)).unwrap().unwrap();
    }
    assert!(peers::remove(&c, p1).unwrap());
    assert!(groups::remove(&c, g.id).unwrap());
    assert_eq!(items(&c, a.id), [("peer".to_string(), p2)], "폴더는 남고 지운 타일 소속만 빠짐");
    let spki: Vec<u8> = c.query_row("SELECT spki FROM peers WHERE id = ?1", [p2], |r| r.get(0)).unwrap();
    assert!(peers::remove_spki(&c, &spki).unwrap());
    assert!(items(&c, a.id).is_empty());
    let b = rail_folders::add(&c, "B").unwrap();
    let p3 = peer(&c, "p3");
    rail_folders::put(&c, "peer", p3, Some(b.id)).unwrap().unwrap();
    assert!(rail_folders::remove(&c, b.id).unwrap());
    let left: i64 = c.query_row("SELECT count(*) FROM rail_folder_items", [], |r| r.get(0)).unwrap();
    assert_eq!(left, 0, "폴더를 지우면 소속도");
}

/// 스키마 34 — 33 에서 올라와도 있던 상대 · 그룹 그대로, 빈 폴더 표.
#[test]
fn schema_34_upgrade_keeps_rows() {
    let p = std::env::temp_dir().join(format!("an-core-rf-up-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&p);
    {
        let c = db::open(&p).unwrap();
        peer(&c, "old");
        groups::add(&c, "옛 그룹").unwrap();
        c.execute_batch("DROP TABLE rail_folder_items; DROP TABLE rail_folders; PRAGMA user_version = 33;").unwrap();
    }
    let c = db::open(&p).unwrap();
    assert_eq!(db::user_version(&c).unwrap(), db::SCHEMA_VERSION);
    assert_eq!(peers::list(&c).unwrap().len(), 1);
    assert_eq!(groups::list(&c).unwrap().len(), 1);
    assert!(rail_folders::list(&c).unwrap().is_empty());
}
