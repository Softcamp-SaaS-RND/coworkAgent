//! 스키마 35 · 36(메모) · 처음 색 흰색 · 레일 폭 · 대화 글자색 · 페어링 해제 상대 기록 지우기.
use an_core::chat::{self, Dir, State};
use an_core::{agents, db, groups, peers, rail_folders, run_opts, settings};

fn conn(tag: &str) -> db::Connection {
    let p = std::env::temp_dir().join(format!("an-core-um-{tag}-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&p);
    db::open(&p).unwrap()
}

/// 새 에이전트 · 상대 · 그룹 · 필터의 처음 색 = 흰색, 다시 hello(갱신)는 색을 그대로 둔다.
#[test]
fn new_rows_start_white() {
    let c = conn("white");
    assert_eq!(db::user_version(&c).unwrap(), db::SCHEMA_VERSION);
    assert_eq!(agents::add(&c, "a", "/a", "").unwrap().color, "white");
    let p = peers::upsert(&c, b"k1", "상대", "h", "127.0.0.1:1", "r1").unwrap();
    assert_eq!(p.color, "white");
    assert!(peers::set_color(&c, p.id, "peer-2").unwrap());
    let again = peers::upsert(&c, b"k1", "상대", "h", "127.0.0.1:2", "r2").unwrap();
    assert_eq!(again.color, "peer-2", "다시 hello 는 고른 색 그대로");
    assert_eq!(groups::add(&c, "그룹").unwrap().color, "white");
    let f = rail_folders::add(&c, "필터").unwrap();
    assert_eq!(f.color, "white");
    assert!(rail_folders::set_color(&c, f.id, "peer-4").unwrap());
    assert_eq!(rail_folders::by_id(&c, f.id).unwrap().unwrap().color, "peer-4");
    assert!(!rail_folders::set_color(&c, 999, "peer-4").unwrap(), "없는 필터");
}

/// 34 → 35 — 있던 에이전트 · 상대 · 그룹 색 그대로, 있던 필터 = 흰색, 대화 글자색 = 기본.
#[test]
fn schema_35_upgrade_keeps_colors() {
    let p = std::env::temp_dir().join(format!("an-core-um-up-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&p);
    let (a, pe, g);
    {
        let c = db::open(&p).unwrap();
        a = agents::add(&c, "a", "/a", "").unwrap().id;
        c.execute("UPDATE agents SET color = 'peer-1' WHERE id = ?1", [a]).unwrap();
        pe = peers::upsert(&c, b"k", "상대", "h", "127.0.0.1:1", "r").unwrap().id;
        c.execute("UPDATE peers SET color = 'peer-3' WHERE id = ?1", [pe]).unwrap();
        g = groups::add(&c, "그룹").unwrap().id;
        c.execute("UPDATE groups SET color = 'agent-tile' WHERE id = ?1", [g]).unwrap();
        c.execute_batch(
            "CREATE TABLE rf_old (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL UNIQUE, pos INTEGER NOT NULL DEFAULT 0, open INTEGER NOT NULL DEFAULT 1);
             DROP TABLE rail_folders; ALTER TABLE rf_old RENAME TO rail_folders;
             INSERT INTO rail_folders (name, pos, open) VALUES ('옛 폴더', 0, 1);
             ALTER TABLE conversations DROP COLUMN title_color;
             PRAGMA user_version = 34;",
        )
        .unwrap();
        chat::open_conversation(&c, "u-old", pe, "a", Dir::Out).unwrap();
    }
    let c = db::open(&p).unwrap();
    assert_eq!(db::user_version(&c).unwrap(), db::SCHEMA_VERSION);
    assert_eq!(agents::list(&c).unwrap().into_iter().find(|x| x.id == a).unwrap().color, "peer-1");
    assert_eq!(peers::by_id(&c, pe).unwrap().unwrap().color, "peer-3");
    assert_eq!(groups::by_id(&c, g).unwrap().unwrap().color, "agent-tile");
    let fs = rail_folders::list(&c).unwrap();
    assert_eq!((fs.len(), fs[0].name.as_str(), fs[0].color.as_str()), (1, "옛 폴더", "white"));
    assert_eq!(chat::summaries(&c).unwrap()[0].title_color, None);
}

/// 레일 폭 — 없거나 범위 밖이면 `None`, 64 · 360 받음.
#[test]
fn rail_width_reads_range() {
    let c = conn("rw");
    assert_eq!(run_opts::rail_width(&c).unwrap(), None);
    for (v, want) in [("64", Some(64)), ("360", Some(360)), ("63", None), ("361", None), ("x", None)] {
        settings::set(&c, run_opts::RAIL_WIDTH_KEY, v).unwrap();
        assert_eq!(run_opts::rail_width(&c).unwrap(), want, "{v}");
    }
}

/// 대화 글자색 — 쓰기 · 지우기 · 값 검사(흰색 · 틀린 값 거절), 목록에 보인다.
#[test]
fn title_color_set_and_clear() {
    let c = conn("tc");
    let pe = peers::upsert(&c, b"k", "상대", "h", "127.0.0.1:1", "r").unwrap().id;
    let conv = chat::open_conversation(&c, "u1", pe, "a", Dir::Out).unwrap();
    assert_eq!(run_opts::clean_title_color("").unwrap(), None);
    assert_eq!(run_opts::clean_title_color("peer-5").unwrap().as_deref(), Some("peer-5"));
    assert!(run_opts::clean_title_color("white").is_err(), "흰색은 글자색이 아니다");
    assert!(run_opts::clean_title_color("red").is_err());
    assert!(chat::set_title_color(&c, conv.id, Some("peer-2")).unwrap());
    assert_eq!(chat::summaries(&c).unwrap()[0].title_color.as_deref(), Some("peer-2"));
    assert_eq!(chat::marks(&c, conv.id).unwrap().unwrap().2.as_deref(), Some("peer-2"));
    assert!(chat::set_title_color(&c, conv.id, None).unwrap());
    assert_eq!(chat::summaries(&c).unwrap()[0].title_color, None);
    assert!(!chat::set_title_color(&c, 999, None).unwrap(), "없는 대화");
}

/// 페어링 해제 상대 기록 지우기 — 그 상대 대화 · 글 · 남은 보낼 행 · 묘비만, 다른 상대 대화는 그대로.
#[test]
fn forget_peer_convs_only_that_peer() {
    let c = conn("fg");
    let gone = peers::upsert(&c, b"k1", "옛 상대", "h", "127.0.0.1:1", "r").unwrap().id;
    let keep = peers::upsert(&c, b"k2", "상대", "h", "127.0.0.1:2", "r").unwrap().id;
    for (u, p) in [("g1", gone), ("g2", gone), ("k1", keep)] {
        let conv = chat::open_conversation(&c, u, p, "a", Dir::Out).unwrap();
        chat::add_human(&c, conv.id, &format!("m-{u}"), "글", State::Done, true, false).unwrap();
    }
    c.execute("INSERT INTO left_convs (uuid, peer_id, at) VALUES ('old', ?1, 0)", [gone]).unwrap();
    // 대화에 매이지 않은 보낼 행(대화를 지운 뒤 남은 기록 지우기 알림) — 상대 삭제가 지우지 않는 종류.
    for p in [gone, keep] {
        c.execute("INSERT INTO outbox (peer_id, kind, frame, created_at) VALUES (?1, 'clear', '{}', 0)", [p]).unwrap();
    }
    assert!(peers::remove(&c, gone).unwrap());
    assert_eq!(chat::forget_peer_convs(&c, gone).unwrap(), 2);
    let left: Vec<i64> = chat::list(&c).unwrap().into_iter().map(|x| x.peer_id).collect();
    assert_eq!(left, [keep], "다른 상대 대화는 남는다");
    let n = |sql: &str| c.query_row(sql, [gone], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!(n("SELECT count(*) FROM messages m JOIN conversations c ON c.id = m.conversation_id WHERE c.peer_id = ?1"), 0);
    assert_eq!(n("SELECT count(*) FROM outbox WHERE peer_id = ?1"), 0);
    assert_eq!(n("SELECT count(*) FROM left_convs WHERE peer_id = ?1"), 0);
    assert_eq!(c.query_row("SELECT count(*) FROM messages", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
    assert_eq!(c.query_row("SELECT count(*) FROM outbox", [], |r| r.get::<_, i64>(0)).unwrap(), 1, "다른 상대 보낼 행은 남는다");
}

/// 대화 메모(스키마 36) — 쓰기 · 지우기 · 값 검사(공백뿐 = 지움, 4000자 · 4001자), 없는 대화. 35 → 36 업그레이드에 열이 생기고 비어 있다.
#[test]
fn conversation_memo() {
    let c = conn("memo");
    let pe = peers::upsert(&c, b"k", "상대", "h", "127.0.0.1:1", "r").unwrap().id;
    let id = chat::open_conversation(&c, "u-memo", pe, "a", Dir::Out).unwrap().id;
    assert_eq!(chat::memo(&c, id).unwrap(), Some(None));
    assert!(chat::set_memo(&c, id, Some("배포는 금요일
- 패치 대기")).unwrap());
    assert_eq!(chat::memo(&c, id).unwrap(), Some(Some("배포는 금요일
- 패치 대기".to_string())));
    assert!(chat::set_memo(&c, id, None).unwrap());
    assert_eq!(chat::memo(&c, id).unwrap(), Some(None));
    assert_eq!(chat::memo(&c, 999).unwrap(), None, "없는 대화");
    assert!(!chat::set_memo(&c, 999, Some("x")).unwrap());
    assert_eq!(run_opts::clean_memo("  
 "), Ok(None));
    assert_eq!(run_opts::clean_memo(" 앞뒤 
"), Ok(Some(" 앞뒤 
".to_string())), "글은 그대로");
    assert!(run_opts::clean_memo(&"가".repeat(run_opts::MEMO_MAX)).is_ok());
    assert!(run_opts::clean_memo(&"가".repeat(run_opts::MEMO_MAX + 1)).is_err());

    let p = std::env::temp_dir().join(format!("an-core-um-memo-up-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&p);
    {
        let c = db::open(&p).unwrap();
        let pe = peers::upsert(&c, b"k", "상대", "h", "127.0.0.1:1", "r").unwrap().id;
        chat::open_conversation(&c, "u-old", pe, "a", Dir::Out).unwrap();
        c.execute_batch("ALTER TABLE conversations DROP COLUMN memo; PRAGMA user_version = 35;").unwrap();
    }
    let c = db::open(&p).unwrap();
    assert_eq!(db::user_version(&c).unwrap(), 36);
    let id = chat::list(&c).unwrap()[0].id;
    assert_eq!(chat::memo(&c, id).unwrap(), Some(None));
}
