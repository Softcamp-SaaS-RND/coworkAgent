use an_core::{db, paths::Paths};
use std::path::PathBuf;

fn temp_root(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("an-core-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn layout_created_under_root() {
    let root = temp_root("layout");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    db::open(&paths.db_file()).unwrap();

    assert!(paths.log_dir().is_dir());
    assert!(paths.db_file().is_file());
    for p in [
        paths.db_file(),
        paths.log_file(),
        paths.lock_file(),
        paths.instance_file(),
        paths.identity_file(),
    ] {
        assert!(p.starts_with(&root), "{p:?} 가 루트 밖");
    }
    // 루트 바로 아래에는 정확히 logs 폴더와 DB 파일만 생긴다.
    let mut names: Vec<_> = std::fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["coworkAgent.db", "logs"]);
}

#[test]
fn db_schema_version_kept_on_reopen() {
    let root = temp_root("dbver");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    assert_eq!(db::SCHEMA_VERSION, 34);
    {
        // 00 이 남긴 스키마 1 파일 — 열면 2 로 오른다.
        let conn = rusqlite::Connection::open(paths.db_file()).unwrap();
        conn.pragma_update(None, "user_version", 1).unwrap();
    }
    {
        let conn = db::open(&paths.db_file()).unwrap();
        assert_eq!(db::user_version(&conn).unwrap(), db::SCHEMA_VERSION);
        assert!(an_core::peers::list(&conn).unwrap().is_empty());
        assert_eq!(an_core::settings::get(&conn, "x").unwrap(), None);
    }
    let conn = db::open(&paths.db_file()).unwrap();
    assert_eq!(db::user_version(&conn).unwrap(), db::SCHEMA_VERSION);
    conn.pragma_update(None, "user_version", db::SCHEMA_VERSION + 1).unwrap();
    drop(conn);
    assert!(
        db::open(&paths.db_file()).is_err(),
        "더 새 스키마는 열지 않는다"
    );
}

#[test]
fn schema5_migration_survives_partial_state() {
    let root = temp_root("partial5");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    {
        // 스키마 4 까지 올린 뒤, 열 하나만 붙고 버전은 4 로 남은 상태(중간에 끊긴 이전 실행).
        let conn = db::open(&paths.db_file()).unwrap();
        conn.execute_batch(
            "ALTER TABLE messages DROP COLUMN duration_ms; ALTER TABLE messages DROP COLUMN turns; PRAGMA user_version = 4;",
        )
        .unwrap();
    }
    let conn = db::open(&paths.db_file()).unwrap();
    assert_eq!(db::user_version(&conn).unwrap(), db::SCHEMA_VERSION);
    let cols: Vec<String> = conn
        .prepare("SELECT name FROM pragma_table_info('messages')")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    for c in ["reply_to", "turns", "duration_ms"] {
        assert!(cols.iter().any(|x| x == c), "{c} 열: {cols:?}");
    }
}

/// 사본을 뜨다 끊겨 남은 반쪽 파일(`.tmp`)은 사본으로 믿지 않는다 — 다음 시작이 온전한 사본을 다시 뜬다.
#[test]
fn migration_backup_ignores_half_written_temp() {
    let root = temp_root("backup-tmp");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    {
        let conn = db::open(&paths.db_file()).unwrap();
        conn.execute_batch(
            "ALTER TABLE messages DROP COLUMN reply_to; ALTER TABLE messages DROP COLUMN turns;
             ALTER TABLE messages DROP COLUMN duration_ms; PRAGMA user_version = 4;
             INSERT INTO settings (key, value) VALUES ('k', 'v4');",
        )
        .unwrap();
    }
    let bak = db::backup_path(&paths.db_file(), 4);
    let mut tmp = bak.clone().into_os_string();
    tmp.push(".tmp");
    std::fs::write(&tmp, b"half").unwrap();
    db::open(&paths.db_file()).unwrap();
    assert!(!std::path::Path::new(&tmp).exists(), "반쪽 임시 파일은 지운다");
    let old = rusqlite::Connection::open(&bak).unwrap();
    assert_eq!(db::user_version(&old).unwrap(), 4, "온전한 사본");
}

/// 30 — 새로 고침 경로 색인(보내기 줄 글 · 대화 안 순서)을 질의가 실제로 쓴다.
#[test]
fn schema30_indexes_used() {
    let root = temp_root("idx30");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    let conn = db::open(&paths.db_file()).unwrap();
    let plan = |sql: &str| -> String {
        conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
            .unwrap()
            .query_map([], |r| r.get::<_, String>(3))
            .unwrap()
            .map(Result::unwrap)
            .collect::<Vec<_>>()
            .join(" / ")
    };
    let o = plan("SELECT id FROM outbox WHERE msg_id = 1 ORDER BY id DESC LIMIT 1");
    assert!(o.contains("outbox_msg"), "{o}");
    let m = plan("SELECT uuid FROM messages WHERE conversation_id = 1 ORDER BY lc DESC, uuid DESC LIMIT 1");
    assert!(m.contains("messages_conv_lc"), "{m}");
}

#[test]
fn migration_keeps_backup_for_rollback() {
    let root = temp_root("backup");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    {
        let conn = db::open(&paths.db_file()).unwrap();
        // 스키마 4 DB 에 설정 한 줄 — 이전 실행 파일이 쓰던 상태.
        conn.execute_batch(
            "ALTER TABLE messages DROP COLUMN reply_to; ALTER TABLE messages DROP COLUMN turns;
             ALTER TABLE messages DROP COLUMN duration_ms; PRAGMA user_version = 4;
             INSERT INTO settings (key, value) VALUES ('k', 'v4');",
        )
        .unwrap();
    }
    assert!(
        !db::backup_path(&paths.db_file(), 0).exists(),
        "새 DB 는 사본이 없다"
    );
    db::open(&paths.db_file()).unwrap();
    // 올리기 전 스키마 4 사본 — 이전 실행 파일이 열 수 있는 그대로.
    let old = rusqlite::Connection::open(db::backup_path(&paths.db_file(), 4)).unwrap();
    assert_eq!(db::user_version(&old).unwrap(), 4);
    let v: String = old
        .query_row("SELECT value FROM settings WHERE key = 'k'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(v, "v4");
}

#[test]
fn schema6_fills_mine_exec() {
    let root = temp_root("schema6");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    {
        // 스키마 5 이력: 보낸 대화(사람 글 → 답) · 받은 대화(사람 글 → 답).
        let conn = db::open(&paths.db_file()).unwrap();
        conn.execute_batch(
            "ALTER TABLE messages DROP COLUMN mine; ALTER TABLE messages DROP COLUMN exec; PRAGMA user_version = 5;
             INSERT INTO conversations (id, uuid, peer_id, agent, dir, created_at) VALUES (1, 'o', 1, 'a', 'out', 0), (2, 'i', 1, 'a', 'in', 0);
             INSERT INTO messages (id, uuid, conversation_id, author, text, state, created_at) VALUES
               (1, 'm1', 1, 'human', 'q', 'done', 0), (2, 'm2', 1, 'agent', 'a', 'done', 0),
               (3, 'm3', 2, 'human', 'q', 'done', 0), (4, 'm4', 2, 'agent', 'a', 'done', 0);",
        )
        .unwrap();
    }
    let conn = db::open(&paths.db_file()).unwrap();
    assert_eq!(db::user_version(&conn).unwrap(), db::SCHEMA_VERSION);
    let flags = |conv| -> Vec<(bool, bool)> {
        an_core::chat::messages(&conn, conv)
            .unwrap()
            .iter()
            .map(|m| (m.mine, m.exec))
            .collect()
    };
    // 보낸 쪽: 내 사람 글(실행 요청) · 상대 에이전트 답. 받은 쪽: 상대 사람 글(실행 요청) · 내 에이전트 답.
    assert_eq!(flags(1), [(true, true), (false, false)]);
    assert_eq!(flags(2), [(false, true), (true, false)]);
}

#[test]
fn schema7_relay_columns() {
    let root = temp_root("schema7");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    {
        let conn = db::open(&paths.db_file()).unwrap();
        conn.execute_batch(
            "ALTER TABLE conversations DROP COLUMN relay_blocked; ALTER TABLE conversations DROP COLUMN relay_on;
             PRAGMA user_version = 6;
             INSERT INTO conversations (id, uuid, peer_id, agent, dir, created_at) VALUES (1, 'o', 1, 'a', 'out', 0);",
        )
        .unwrap();
    }
    let conn = db::open(&paths.db_file()).unwrap();
    assert_eq!(db::user_version(&conn).unwrap(), db::SCHEMA_VERSION);
    let c = an_core::chat::by_id(&conn, 1).unwrap().unwrap();
    assert_eq!(
        (c.relay, c.relay_blocked),
        (None, false),
        "이전 대화는 자동 왕복 아님"
    );
    an_core::chat::set_relay(&conn, 1, "mine", 3).unwrap();
    assert_eq!(an_core::chat::relay_step(&conn, 1).unwrap(), 1);
    an_core::chat::relay_on(&conn, 1, false, false).unwrap();
    let r = an_core::chat::by_id(&conn, 1)
        .unwrap()
        .unwrap()
        .relay
        .unwrap();
    assert_eq!(
        (r.agent.as_str(), r.cap, r.count, r.on),
        ("mine", 3, 1, false)
    );
    an_core::chat::relay_on(&conn, 1, true, true).unwrap();
    let r = an_core::chat::by_id(&conn, 1)
        .unwrap()
        .unwrap()
        .relay
        .unwrap();
    assert_eq!((r.count, r.on), (0, true), "재개는 카운트 0");
}

#[test]
fn schema8_via_column() {
    let root = temp_root("schema8");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    {
        let conn = db::open(&paths.db_file()).unwrap();
        conn.execute_batch(
            "ALTER TABLE messages DROP COLUMN via; PRAGMA user_version = 7;
             INSERT INTO conversations (id, uuid, peer_id, agent, dir, created_at) VALUES (1, 'o', 1, 'a', 'out', 0);
             INSERT INTO messages (id, uuid, conversation_id, author, text, state, created_at, mine, exec, lc)
             VALUES (1, 'm', 1, 'human', 'x', 'done', 0, 1, 1, 1);",
        )
        .unwrap();
    }
    let conn = db::open(&paths.db_file()).unwrap();
    assert_eq!(db::user_version(&conn).unwrap(), db::SCHEMA_VERSION);
    assert_eq!(
        an_core::chat::messages(&conn, 1).unwrap()[0].via,
        None,
        "이전 글은 웹UI(사람)"
    );
    an_core::chat::set_via(&conn, 1, Some("cli")).unwrap();
    assert_eq!(
        an_core::chat::messages(&conn, 1).unwrap()[0].via.as_deref(),
        Some("cli")
    );
}

#[test]
fn schema9_group_model_columns() {
    let root = temp_root("schema9");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    {
        let conn = db::open(&paths.db_file()).unwrap();
        conn.execute_batch(
            "ALTER TABLE peers DROP COLUMN effort; ALTER TABLE peers DROP COLUMN model; ALTER TABLE peers DROP COLUMN grp;
             ALTER TABLE agents DROP COLUMN grp; PRAGMA user_version = 8;
             INSERT INTO peers (id, spki, name, host, addr, round, created_at) VALUES (1, x'01', 'p', 'h', '1.2.3.4:1', 'r', 0);
             INSERT INTO agents (id, name, folder, tools, created_at) VALUES (1, 'a', 'D:\\x', 'Read', 0);",
        )
        .unwrap();
    }
    let conn = db::open(&paths.db_file()).unwrap();
    assert_eq!(db::user_version(&conn).unwrap(), db::SCHEMA_VERSION);
    assert!(
        db::backup_path(&paths.db_file(), 8).exists(),
        "올리기 전 사본"
    );
    let p = an_core::peers::by_id(&conn, 1).unwrap().unwrap();
    assert_eq!(
        (p.group, p.model, p.effort),
        (None, None, None),
        "이전 피어는 그룹 · 덮어쓰기 없음"
    );
    assert!(an_core::peers::set_meta(&conn, 1, Some("개발팀"), Some("opus"), Some("max")).unwrap());
    let p = an_core::peers::by_id(&conn, 1).unwrap().unwrap();
    assert_eq!(
        (p.group.as_deref(), p.model.as_deref(), p.effort.as_deref()),
        (Some("개발팀"), Some("opus"), Some("max"))
    );
    let a = an_core::agents::by_name(&conn, "a").unwrap().unwrap();
    assert_eq!(a.group, None);
    // 받은 대화의 세션 — 폴더가 바뀌면 비워진다(세션은 폴더에 묶여 있다). 같은 이름의 원격 에이전트 대화(out)는 그대로.
    use an_core::chat::{self, Dir};
    let inbound = chat::open_conversation(&conn, "u-in", 1, "a", Dir::In).unwrap();
    let outbound = chat::open_conversation(&conn, "u-out", 1, "a", Dir::Out).unwrap();
    for c in [&inbound, &outbound] {
        chat::set_session(&conn, c.id, "s1").unwrap();
    }
    let session = |id| chat::by_id(&conn, id).unwrap().unwrap().session;
    an_core::agents::update(&conn, a.id, "D:\\x", "", None, false, false).unwrap();
    assert_eq!(
        session(inbound.id).as_deref(),
        Some("s1"),
        "폴더 그대로면 유지"
    );
    let a = an_core::agents::update(&conn, a.id, "D:\\y", "지시", Some("문서"), false, false)
        .unwrap()
        .unwrap();
    assert_eq!(
        (
            a.name.as_str(),
            a.folder.as_str(),
            a.prompt.as_str(),
            a.group.as_deref()
        ),
        ("a", "D:\\y", "지시", Some("문서")),
        "이름은 그대로"
    );
    assert_eq!(session(inbound.id), None, "폴더가 바뀌면 새 세션");
    assert_eq!(session(outbound.id).as_deref(), Some("s1"));
    assert_eq!(
        an_core::agents::update(&conn, 999, "D:\\y", "", None, false, false).unwrap(),
        None
    );
}

#[test]
fn schema10_title_alias_icon() {
    let root = temp_root("schema10");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    {
        let conn = db::open(&paths.db_file()).unwrap();
        conn.execute_batch(
            "ALTER TABLE conversations DROP COLUMN title; ALTER TABLE peers DROP COLUMN icon; ALTER TABLE peers DROP COLUMN alias;
             PRAGMA user_version = 9;
             INSERT INTO peers (id, spki, name, host, addr, round, created_at) VALUES (1, x'01', 'p', 'h', '1.2.3.4:1', 'r', 0);",
        )
        .unwrap();
    }
    let conn = db::open(&paths.db_file()).unwrap();
    assert_eq!(db::user_version(&conn).unwrap(), db::SCHEMA_VERSION);
    assert!(
        db::backup_path(&paths.db_file(), 9).exists(),
        "올리기 전 사본"
    );
    use an_core::peers;
    let p = peers::by_id(&conn, 1).unwrap().unwrap();
    assert_eq!(
        (p.alias, p.icon),
        (None, None),
        "이전 피어는 표시 이름 · 아이콘 없음"
    );
    let icon = format!("{}AAAA", an_core::run_opts::ICON_PREFIX);
    assert!(peers::set_tile(&conn, 1, Some("세일즈"), Some(&icon)).unwrap());
    let p = peers::by_id(&conn, 1).unwrap().unwrap();
    assert_eq!(
        (p.alias.as_deref(), p.icon.as_deref(), p.name.as_str()),
        (Some("세일즈"), Some(icon.as_str()), "p"),
        "원래 이름은 그대로"
    );
    assert!(!peers::set_tile(&conn, 9, None, None).unwrap(), "없는 피어");
    // 다시 hello(upsert)해도 이 PC 의 표시는 남는다.
    peers::upsert(&conn, &[1u8], "p2", "h2", "1.2.3.4:2", "r2").unwrap();
    let p = peers::by_id(&conn, 1).unwrap().unwrap();
    assert_eq!(
        (p.alias.as_deref(), p.name.as_str()),
        (Some("세일즈"), "p2")
    );
    // 대화 제목 — 붙인 제목이 첫 사람 글 앞부분보다 먼저, 지우면 다시 앞부분.
    use an_core::chat::{self, Dir, State};
    let c = chat::open_conversation(&conn, "u1", 1, "guide", Dir::Out).unwrap();
    chat::add_human(&conn, c.id, "m1", &"배".repeat(50), State::Done, true, true).unwrap();
    let title = |conn: &db::Connection| chat::summaries(conn).unwrap()[0].title.clone();
    assert_eq!(
        title(&conn),
        "배".repeat(chat::TITLE_CHARS),
        "붙인 제목 없음 = 앞부분"
    );
    let long = "제".repeat(an_core::run_opts::MAX_TITLE_CHARS);
    assert!(chat::set_title(&conn, c.id, Some(&long)).unwrap());
    assert_eq!(
        title(&conn),
        long,
        "붙인 제목은 앞부분 길이로 자르지 않는다"
    );
    assert!(chat::set_title(&conn, c.id, None).unwrap());
    assert_eq!(title(&conn), "배".repeat(chat::TITLE_CHARS));
    assert!(
        !chat::set_title(&conn, 999, Some("x")).unwrap(),
        "없는 대화"
    );
}

/// 스키마 11 — ★ · 읽음 · 저장 · 답의 실행 옵션 · 내 활동을 본 마지막 항목 · 자동 왕복 기록 · 대화별 색인. 이전 대화는 다 읽은 것, 이전 글은
/// 본 것으로.
#[test]
fn schema11_workspace() {
    let root = temp_root("schema11");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    {
        let conn = db::open(&paths.db_file()).unwrap();
        conn.execute_batch(
            "ALTER TABLE conversations DROP COLUMN starred_at; ALTER TABLE conversations DROP COLUMN read_id;
             ALTER TABLE messages DROP COLUMN saved_at; ALTER TABLE messages DROP COLUMN model;
             ALTER TABLE messages DROP COLUMN effort; ALTER TABLE peers DROP COLUMN activity_seen_msg;
             ALTER TABLE peers DROP COLUMN activity_seen_event; DROP INDEX messages_by_conv;
             DROP TABLE relay_events;
             PRAGMA user_version = 10;
             INSERT INTO peers (id, spki, name, host, addr, round, created_at) VALUES (1, x'01', 'p', 'h', '1.2.3.4:1', 'r', 0);
             INSERT INTO conversations (id, uuid, peer_id, agent, dir, created_at) VALUES (1, 'c1', 1, 'review', 'out', 0);
             INSERT INTO messages (id, uuid, conversation_id, author, text, state, created_at, mine, exec, lc)
               VALUES (1, 'm1', 1, 'human', '질문', 'done', 0, 1, 1, 1), (2, 'm2', 1, 'agent', '답', 'done', 0, 0, 0, 2);",
        )
        .unwrap();
    }
    let conn = db::open(&paths.db_file()).unwrap();
    assert_eq!(db::user_version(&conn).unwrap(), db::SCHEMA_VERSION);
    assert!(
        db::backup_path(&paths.db_file(), 10).exists(),
        "올리기 전 사본"
    );
    use an_core::chat;
    let s = chat::summaries(&conn).unwrap().remove(0);
    assert_eq!(
        (s.starred, s.unread),
        (false, 0),
        "이전 대화는 다 읽은 것으로"
    );
    let seen: (Option<i64>, Option<i64>) = conn
        .query_row(
            "SELECT activity_seen_msg, activity_seen_event FROM peers WHERE id = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(
        seen,
        (Some(2), Some(0)),
        "내 활동은 올린 때의 마지막 글 · 기록까지 본 것으로"
    );
    assert_eq!(
        chat::activity_unseen(&conn, None).unwrap(),
        0,
        "이전 글은 본 것으로"
    );
    // 본 뒤 실패로 바뀐 내 글 — 글 id 는 그대로라 실패 기록(`relay_events.message_id`)으로 다시 센다, 한 번만.
    chat::set_state(&conn, 1, chat::State::Error).unwrap();
    chat::set_state(&conn, 1, chat::State::Error).unwrap();
    assert_eq!(chat::activity_unseen(&conn, None).unwrap(), 1, "늦은 실패");
    let m = chat::messages(&conn, 1).unwrap().remove(1);
    assert_eq!((m.saved_at, m.model, m.effort), (None, None, None));
    chat::add_relay_event(&conn, 1, chat::RelayMark::End, "상한 도달").unwrap();
    let ended: (String, String, i64) = conn
        .query_row(
            "SELECT kind, detail, conversation_id FROM relay_events ORDER BY id DESC LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(ended, ("end".into(), "상한 도달".into(), 1));
    // 자동 왕복 기록은 남지만 내 활동에는 들지 않는다(#1q).
    assert!(chat::activity(&conn, None, chat::ActivityFilter::All, None, 10)
        .unwrap()
        .iter()
        .all(|a| a.detail.as_deref() != Some("상한 도달")));
    // 대화별 글 · 자동 왕복 기록 색인 — 5초 새로 고침의 대화 목록 · 안 읽음 · 내 활동이 표 전체를 훑지 않게.
    let names: Vec<String> = conn
        .prepare(
            "SELECT name FROM sqlite_master WHERE type = 'index'
               AND name IN ('messages_by_conv', 'relay_events_by_conv', 'relay_events_by_message') ORDER BY name",
        )
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        names,
        [
            "messages_by_conv",
            "relay_events_by_conv",
            "relay_events_by_message"
        ]
    );
}

/// 스키마 12 — 질의 · 요청 · 완료 · 멘션 · 거절 사유(글) · 접속 상태(상대) · 멘션한 에이전트 세션 표. 이전 글은 질의 · 대화 에이전트, 이전 상대는 접속
/// 기록 없음. 집중 설정 · 접속 기록 · 에이전트 세션의 읽고 쓰기, 폴더가 바뀌면 그 에이전트의 세션을 두 곳 모두 지운다.
#[test]
fn schema12_focus_mention() {
    let root = temp_root("schema12");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    {
        let conn = db::open(&paths.db_file()).unwrap();
        conn.execute_batch(
            "ALTER TABLE messages DROP COLUMN request; ALTER TABLE messages DROP COLUMN done_at;
             ALTER TABLE messages DROP COLUMN agent; ALTER TABLE messages DROP COLUMN refused;
             ALTER TABLE peers DROP COLUMN seen_at; ALTER TABLE peers DROP COLUMN focus;
             DROP TABLE agent_sessions; ALTER TABLE agents DROP COLUMN uid;
             PRAGMA user_version = 11;
             INSERT INTO agents (id, name, folder, tools, prompt, created_at) VALUES (5, 'old', '/o', 'Read', '', 0);
             INSERT INTO peers (id, spki, name, host, addr, round, created_at) VALUES (1, x'01', 'p', 'h', '1.2.3.4:1', 'r', 0);
             INSERT INTO conversations (id, uuid, peer_id, agent, dir, session, created_at) VALUES (1, 'c1', 1, 'review', 'in', 's1', 0);
             INSERT INTO messages (id, uuid, conversation_id, author, text, state, created_at, mine, exec, lc)
               VALUES (1, 'm1', 1, 'human', '질문', 'done', 0, 0, 1, 1);",
        )
        .unwrap();
    }
    let conn = db::open(&paths.db_file()).unwrap();
    assert_eq!(db::user_version(&conn).unwrap(), db::SCHEMA_VERSION);
    assert!(
        db::backup_path(&paths.db_file(), 11).exists(),
        "올리기 전 사본"
    );
    use an_core::{agents, chat, peers, settings};
    let m = chat::messages(&conn, 1).unwrap().remove(0);
    assert_eq!(
        (
            m.request,
            m.req_state,
            m.agent.as_deref(),
            m.refused.as_deref()
        ),
        (false, None, None, None),
        "이전 글 = 질의 · 대화 에이전트"
    );
    let p = peers::by_id(&conn, 1).unwrap().unwrap();
    assert_eq!((p.seen_at, p.focus), (None, false));
    // 이전 에이전트에도 세대(uid)를 채운다.
    let old = agents::by_name(&conn, "old").unwrap().unwrap();
    assert_eq!(old.uid.len(), 32, "{old:?}");
    assert!(peers::set_presence(&conn, 1, true).unwrap());
    let p = peers::by_id(&conn, 1).unwrap().unwrap();
    assert!(p.seen_at.is_some_and(|t| t > 0) && p.focus, "{p:?}");
    assert!(!peers::set_presence(&conn, 9, true).unwrap(), "없는 상대");
    // 집중 — 이 PC 설정, `1` 만 켜짐.
    assert!(!settings::focus(&conn).unwrap());
    settings::set(&conn, settings::FOCUS_KEY, "1").unwrap();
    assert!(settings::focus(&conn).unwrap());
    settings::set(&conn, settings::FOCUS_KEY, "0").unwrap();
    assert!(!settings::focus(&conn).unwrap());
    // 멘션한 에이전트의 세션은 따로, 대화 에이전트 세션(`conversations.session`)은 그대로. 폴더가 바뀌면 둘 다 지운다.
    let review = agents::add(&conn, "review", "/a", "").unwrap();
    agents::add(&conn, "lint", "/b", "").unwrap();
    assert_eq!(chat::agent_session(&conn, 1, "lint").unwrap(), None);
    chat::set_agent_session(&conn, 1, "lint", "s2").unwrap();
    chat::set_agent_session(&conn, 1, "review", "s3").unwrap();
    assert_eq!(
        chat::agent_session(&conn, 1, "lint").unwrap().as_deref(),
        Some("s2")
    );
    assert_eq!(
        chat::by_id(&conn, 1).unwrap().unwrap().session.as_deref(),
        Some("s1")
    );
    let moved = agents::update(&conn, review.id, "/c", "", None, false, false)
        .unwrap()
        .unwrap();
    assert_ne!(moved.uid, review.uid, "폴더를 바꾸면 새 세대");
    let same = agents::update(&conn, review.id, "/c", "지시", None, false, false)
        .unwrap()
        .unwrap();
    assert_eq!(same.uid, moved.uid, "폴더 그대로면 세대 그대로");
    // 상위 읽기(#05-2)를 바꿔도 새 세대 · 세션 비움 — 끈 뒤 위 폴더 내용이 든 세션을 잇지 않게.
    chat::set_agent_session(&conn, 1, "review", "s4").unwrap();
    let up = agents::update(&conn, review.id, "/c", "지시", None, true, false)
        .unwrap()
        .unwrap();
    assert!(up.parent_read && up.uid != same.uid, "{up:?}");
    assert_eq!(chat::agent_session(&conn, 1, "review").unwrap(), None);
    assert!(!agents::add(&conn, "plain", "/d", "").unwrap().parent_read, "기본 끔");
    assert!(agents::add_with(&conn, "wide", "/e", "", true, false, "claude", true).unwrap().parent_read);
    // 셸 허용(#05-3)도 기본 끔, 바꾸면 새 세대 · 세션 비움 — 끈 뒤 셸 출력이 든 세션을 잇지 않게.
    assert!(!agents::add(&conn, "plain2", "/f", "").unwrap().shell, "셸 기본 끔");
    assert!(agents::add_with(&conn, "sh", "/g", "", false, true, "claude", true).unwrap().shell);
    chat::set_agent_session(&conn, 1, "review", "s5").unwrap();
    let sh = agents::update(&conn, review.id, "/c", "지시", None, true, true)
        .unwrap()
        .unwrap();
    assert!(sh.shell && sh.uid != up.uid, "{sh:?}");
    assert_eq!(chat::agent_session(&conn, 1, "review").unwrap(), None);
    assert_eq!(chat::by_id(&conn, 1).unwrap().unwrap().session, None);
    assert_eq!(chat::agent_session(&conn, 1, "review").unwrap(), None);
    assert_eq!(
        chat::agent_session(&conn, 1, "lint").unwrap().as_deref(),
        Some("s2"),
        "다른 에이전트 세션은 그대로"
    );
    // 지워도 그 에이전트 세션을 비운다(같은 이름을 다시 등록해도 옛 세션을 잇지 않게).
    let lint = agents::by_name(&conn, "lint").unwrap().unwrap();
    assert!(agents::remove(&conn, lint.id).unwrap());
    assert_eq!(chat::agent_session(&conn, 1, "lint").unwrap(), None);
    assert!(!agents::remove(&conn, lint.id).unwrap(), "없는 id");
}

/// 옛 루트 — DB · 신원 · 로그 · 잠금.
/// 26(#1z-7): 에이전트 아이콘 색 — 있던 에이전트는 기본 `agent-tile`, 색만 바꾸면 세대 · 세션 그대로.
#[test]
fn schema26_agent_color() {
    use an_core::{agents, chat};
    let root = temp_root("schema26");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    {
        let conn = db::open(&paths.db_file()).unwrap();
        conn.execute_batch(
            "ALTER TABLE agents DROP COLUMN color; PRAGMA user_version = 25;
             INSERT INTO agents (id, name, folder, tools, prompt, created_at) VALUES (5, 'old', '/o', 'Read', '', 0);",
        )
        .unwrap();
    }
    let conn = db::open(&paths.db_file()).unwrap();
    assert_eq!(db::user_version(&conn).unwrap(), db::SCHEMA_VERSION);
    let old = agents::by_id(&conn, 5).unwrap().unwrap();
    assert_eq!(old.color, agents::ICON_COLORS[0], "있던 에이전트는 기본 색");
    assert_eq!(agents::add(&conn, "new", "/n", "").unwrap().color, "agent-tile", "새 에이전트도 기본 색");
    conn.execute_batch(
        "INSERT INTO peers (id, spki, name, host, addr, round, created_at) VALUES (1, x'01', 'p', 'h', '1.2.3.4:1', 'r', 0);
         INSERT INTO conversations (id, uuid, peer_id, agent, dir, session, created_at) VALUES (1, 'c1', 1, 'old', 'in', 's1', 0);",
    )
    .unwrap();
    agents::set_color(&conn, 5, "peer-3").unwrap();
    let now = agents::by_id(&conn, 5).unwrap().unwrap();
    assert_eq!((now.color.as_str(), now.uid.as_str()), ("peer-3", old.uid.as_str()), "색만 바꾸면 세대 그대로");
    assert_eq!(chat::by_id(&conn, 1).unwrap().unwrap().session.as_deref(), Some("s1"), "세션 그대로");
    assert_eq!(agents::ICON_COLORS, ["agent-tile", "peer-1", "peer-2", "peer-3", "peer-4", "peer-5", "white"]);
}

/// 27(#1z-9): 실행 도구 · Codex Git 확인 건너뜀 — 있던 에이전트는 Claude Code · 켬, 건너뜀만 바꾸면 세대 · 세션 그대로.
#[test]
fn schema27_agent_engine() {
    use an_core::{agents, chat};
    let root = temp_root("schema27");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    {
        let conn = db::open(&paths.db_file()).unwrap();
        conn.execute_batch(
            "ALTER TABLE agents DROP COLUMN engine; ALTER TABLE agents DROP COLUMN skip_git; PRAGMA user_version = 26;
             INSERT INTO agents (id, name, folder, tools, prompt, created_at) VALUES (5, 'old', '/o', 'Read', '', 0);",
        )
        .unwrap();
    }
    let conn = db::open(&paths.db_file()).unwrap();
    assert_eq!(db::user_version(&conn).unwrap(), db::SCHEMA_VERSION);
    let old = agents::by_id(&conn, 5).unwrap().unwrap();
    assert_eq!((old.engine.as_str(), old.skip_git), ("claude", true), "있던 에이전트는 Claude Code");
    let cx = agents::add_with(&conn, "cx", "/c", "", false, false, agents::CODEX, false).unwrap();
    assert_eq!((cx.engine.as_str(), cx.skip_git), ("codex", false));
    conn.execute_batch(
        "INSERT INTO peers (id, spki, name, host, addr, round, created_at) VALUES (1, x'01', 'p', 'h', '1.2.3.4:1', 'r', 0);
         INSERT INTO conversations (id, uuid, peer_id, agent, dir, session, created_at) VALUES (1, 'c1', 1, 'cx', 'in', 't1', 0);",
    )
    .unwrap();
    agents::set_skip_git(&conn, cx.id, true).unwrap();
    let now = agents::by_id(&conn, cx.id).unwrap().unwrap();
    assert_eq!((now.skip_git, now.uid.as_str(), now.engine.as_str()), (true, cx.uid.as_str(), "codex"), "건너뜀만 바꾸면 세대 · 도구 그대로");
    assert_eq!(chat::by_id(&conn, 1).unwrap().unwrap().session.as_deref(), Some("t1"), "세션 그대로");
    let moved = agents::update(&conn, cx.id, "/d", "", None, false, false).unwrap().unwrap();
    assert_eq!(moved.engine, "codex", "고쳐도 실행 도구 그대로");
    assert_eq!(agents::ENGINES, ["claude", "codex"]);
}

/// 28(#1z-10): 대화의 마지막 실행 명령 — 있던 대화는 없음. 대화 정보 = 시작 · 마지막 글 · 끝난 압축 · 비우기 수(진행 중 · 실패는 세지 않음).
#[test]
fn schema28_conv_info() {
    use an_core::chat;
    let root = temp_root("schema28");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    {
        let conn = db::open(&paths.db_file()).unwrap();
        conn.execute_batch(
            "ALTER TABLE conversations DROP COLUMN cmd; ALTER TABLE conversations DROP COLUMN cmd_at; PRAGMA user_version = 27;
             INSERT INTO peers (id, spki, name, host, addr, round, created_at) VALUES (1, x'01', 'p', 'h', '1.2.3.4:1', 'r', 0);
             INSERT INTO conversations (id, uuid, peer_id, agent, dir, created_at) VALUES (1, 'c1', 1, 'a', 'in', 100);
             INSERT INTO conversations (id, uuid, peer_id, agent, dir, created_at) VALUES (2, 'c2', 1, 'a', 'out', 50);",
        )
        .unwrap();
    }
    let conn = db::open(&paths.db_file()).unwrap();
    assert_eq!(db::user_version(&conn).unwrap(), db::SCHEMA_VERSION);
    let empty = chat::info(&conn, 2).unwrap().unwrap();
    assert_eq!(
        (empty.created_at, empty.last_at, empty.compacts, empty.last_compact_at, empty.clears, empty.cmd, empty.cmd_at),
        (50, 50, 0, None, 0, None, None),
        "글 없는 대화 = 마지막 = 시작, 있던 대화 = 명령 없음"
    );
    conn.execute_batch(
        "INSERT INTO messages (uuid, conversation_id, author, text, state, created_at) VALUES ('m1', 1, 'human', 'q', 'done', 110);
         INSERT INTO messages (uuid, conversation_id, author, text, state, created_at, ctx_op) VALUES ('m2', 1, 'context', '', 'done', 120, 'compact');
         INSERT INTO messages (uuid, conversation_id, author, text, state, created_at, ctx_op) VALUES ('m3', 1, 'context', '', 'done', 130, 'auto_compact');
         INSERT INTO messages (uuid, conversation_id, author, text, state, created_at, ctx_op) VALUES ('m4', 1, 'context', '', 'error', 140, 'compact');
         INSERT INTO messages (uuid, conversation_id, author, text, state, created_at, ctx_op) VALUES ('m5', 1, 'context', '', 'running', 150, 'clear');
         INSERT INTO messages (uuid, conversation_id, author, text, state, created_at, ctx_op) VALUES ('m6', 1, 'context', '', 'done', 160, 'clear');
         INSERT INTO messages (uuid, conversation_id, author, text, state, created_at) VALUES ('m7', 2, 'human', 'x', 'done', 999);",
    )
    .unwrap();
    chat::set_cmd(&conn, 1, "claude -p", 170).unwrap();
    let i = chat::info(&conn, 1).unwrap().unwrap();
    assert_eq!((i.created_at, i.last_at), (100, 160), "다른 대화 글은 보지 않는다");
    assert_eq!((i.compacts, i.last_compact_at, i.clears), (2, Some(130), 1), "끝난 압축 · 비우기만");
    assert_eq!((i.cmd.as_deref(), i.cmd_at), (Some("claude -p"), Some(170)));
    chat::set_cmd(&conn, 1, "claude -p --resume s", 180).unwrap();
    assert_eq!(chat::info(&conn, 1).unwrap().unwrap().cmd.as_deref(), Some("claude -p --resume s"), "마지막 실행으로 덮는다");
    assert!(chat::info(&conn, 9).unwrap().is_none(), "없는 대화");
}

/// 29(#1z-15): 상대 · 그룹 타일 색 — 있던 행 · 새 행은 여섯 중 무작위 한 색(저장), 다시 hello 해도 그대로, 색만 바꾼다. '나' = 설정(빈 값 = 흑연).
#[test]
fn schema29_tile_color() {
    use an_core::{agents::ICON_COLORS, groups, peers, run_opts, settings};
    let root = temp_root("schema29");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    {
        let conn = db::open(&paths.db_file()).unwrap();
        conn.execute_batch(
            "ALTER TABLE peers DROP COLUMN color; ALTER TABLE groups DROP COLUMN color; PRAGMA user_version = 28;
             INSERT INTO peers (id, spki, name, host, addr, round, created_at) VALUES (1, x'01', 'p', 'h', '1.2.3.4:1', 'r', 0);
             INSERT INTO groups (id, name, pos) VALUES (1, 'g', 0);",
        )
        .unwrap();
    }
    let conn = db::open(&paths.db_file()).unwrap();
    assert_eq!(db::user_version(&conn).unwrap(), db::SCHEMA_VERSION);
    let old = peers::by_id(&conn, 1).unwrap().unwrap();
    assert!(ICON_COLORS.contains(&old.color.as_str()), "있던 상대 = 여섯 중 하나: {}", old.color);
    let g = groups::by_id(&conn, 1).unwrap().unwrap();
    assert!(ICON_COLORS.contains(&g.color.as_str()), "있던 그룹 = 여섯 중 하나: {}", g.color);
    assert_eq!(peers::by_id(&conn, 1).unwrap().unwrap().color, old.color, "저장 — 다시 읽어도 같다");
    // 새 상대 · 그룹 여럿 — 모두 여섯 안, 무작위라 한 색만 나오지 않는다(30 개가 다 같을 확률 6^-29).
    let mut seen = std::collections::HashSet::new();
    for i in 0..30u8 {
        let p = peers::upsert(&conn, &[10, i], "n", "h", "1.2.3.4:9", "r").unwrap();
        assert!(ICON_COLORS.contains(&p.color.as_str()));
        seen.insert(p.color);
        let ng = groups::add(&conn, &format!("g{i}")).unwrap();
        assert!(ICON_COLORS.contains(&ng.color.as_str()));
        seen.insert(ng.color);
    }
    assert!(seen.len() > 1, "무작위: {seen:?}");
    // 색 바꾸기 — 다시 hello(upsert)해도 이 PC 의 색은 남는다.
    assert!(peers::set_color(&conn, 1, "peer-4").unwrap());
    peers::upsert(&conn, &[1u8], "p2", "h2", "1.2.3.4:2", "r2").unwrap();
    assert_eq!(peers::by_id(&conn, 1).unwrap().unwrap().color, "peer-4", "다시 hello 해도 색 그대로");
    assert!(!peers::set_color(&conn, 99, "peer-4").unwrap(), "없는 상대");
    assert!(groups::set_color(&conn, 1, "agent-tile").unwrap());
    assert_eq!(groups::by_id(&conn, 1).unwrap().unwrap().color, "agent-tile");
    assert!(!groups::set_color(&conn, 99, "peer-1").unwrap(), "없는 그룹");
    // 값 검사 — 여섯만.
    for c in ICON_COLORS {
        assert_eq!(run_opts::clean_tile_color(c), Ok(c.to_string()));
    }
    for bad in ["", "red", "peer-6", " peer-1", "rail-2"] {
        assert!(run_opts::clean_tile_color(bad).is_err(), "{bad:?}");
    }
    // '나' — 없거나 틀린 값 = 흑연(None).
    assert_eq!(run_opts::me_tile(&conn).unwrap().2, None);
    settings::set(&conn, run_opts::ME_COLOR_KEY, "peer-2").unwrap();
    assert_eq!(run_opts::me_tile(&conn).unwrap().2.as_deref(), Some("peer-2"));
    settings::set(&conn, run_opts::ME_COLOR_KEY, "bogus").unwrap();
    assert_eq!(run_opts::me_tile(&conn).unwrap().2, None, "틀린 값 = 흑연");
}

fn legacy_root(base: &std::path::Path) -> PathBuf {
    let old = base.join("agentNetwork");
    std::fs::create_dir_all(old.join("logs")).unwrap();
    std::fs::write(old.join("agentNetwork.db"), b"db").unwrap();
    std::fs::write(old.join("identity.key"), b"key").unwrap();
    std::fs::write(old.join("logs").join("agentNetwork.log"), b"log").unwrap();
    std::fs::write(old.join("instance.lock"), b"").unwrap();
    old
}

#[test]
fn legacy_data_adopted() {
    let base = temp_root("legacy");
    let old = legacy_root(&base);
    let paths = Paths::under(base.join("coworkAgent"));
    assert!(paths.adopt_legacy(&old).unwrap(), "옮겼다");
    assert!(!old.exists(), "옛 루트는 지운다");
    assert_eq!(std::fs::read(paths.db_file()).unwrap(), b"db");
    assert_eq!(
        std::fs::read(paths.identity_file()).unwrap(),
        b"key",
        "신원 그대로"
    );
    assert_eq!(std::fs::read(paths.log_file()).unwrap(), b"log");
    assert!(!paths.lock_file().exists(), "잠금 파일은 옮기지 않는다");
    // 다시 불러도 그대로.
    assert!(!paths.adopt_legacy(&old).unwrap());
    // 이전 판(폴더째 옮기기)이 남긴 옛 DB 이름 — 마저 바꾼다.
    std::fs::rename(paths.db_file(), paths.root().join("agentNetwork.db")).unwrap();
    paths.adopt_legacy(&old).unwrap();
    assert_eq!(std::fs::read(paths.db_file()).unwrap(), b"db");
}

#[test]
fn legacy_with_empty_new_root_adopted() {
    // 실패 뒤 남은 빈 새 루트(로그만) — 옛 데이터를 그리로 옮긴다.
    let base = temp_root("legacy-empty");
    let old = legacy_root(&base);
    let paths = Paths::under(base.join("coworkAgent"));
    paths.ensure().unwrap();
    std::fs::write(paths.log_file(), b"new log").unwrap();
    assert!(paths.adopt_legacy(&old).unwrap());
    assert_eq!(std::fs::read(paths.identity_file()).unwrap(), b"key");
    assert_eq!(
        std::fs::read(paths.log_file()).unwrap(),
        b"new log",
        "있는 것은 덮어쓰지 않는다"
    );
}

/// 옮기다 끊긴 상태(DB 는 새 루트 · 신원은 옛 루트에 남음) — 충돌이 아니다, 다음 실행이 마저 옮긴다. 끊긴 트랜잭션 곁 파일도 새 DB 이름으로.
#[test]
fn legacy_half_moved_resumes() {
    let base = temp_root("legacy-half");
    let old = legacy_root(&base);
    std::fs::write(old.join("agentNetwork.db-journal"), b"j").unwrap();
    let paths = Paths::under(base.join("coworkAgent"));
    paths.ensure().unwrap();
    std::fs::rename(old.join("agentNetwork.db"), paths.db_file()).unwrap();
    assert!(paths.adopt_legacy(&old).unwrap(), "이어서 옮겼다");
    assert_eq!(std::fs::read(paths.identity_file()).unwrap(), b"key");
    assert_eq!(std::fs::read(paths.db_file()).unwrap(), b"db");
    assert_eq!(std::fs::read(paths.root().join("coworkAgent.db-journal")).unwrap(), b"j", "곁 파일은 새 DB 이름");
    assert!(!old.exists());
    // DB · 신원은 다 옮겼고 곁 파일(journal)만 남은 채 끊김 — 그것도 마저 옮긴다(DB 를 열기 전에).
    let base = temp_root("legacy-sidecar");
    let old = legacy_root(&base);
    std::fs::write(old.join("agentNetwork.db-journal"), b"j2").unwrap();
    let paths = Paths::under(base.join("coworkAgent"));
    paths.ensure().unwrap();
    std::fs::rename(old.join("agentNetwork.db"), paths.db_file()).unwrap();
    std::fs::rename(old.join("identity.key"), paths.identity_file()).unwrap();
    assert!(paths.adopt_legacy(&old).unwrap(), "곁 파일만 남아도 옮긴다");
    assert_eq!(std::fs::read(paths.root().join("coworkAgent.db-journal")).unwrap(), b"j2");
    assert!(!old.exists());
}

#[test]
fn legacy_conflict_and_running_refused() {
    // 두 루트 모두 데이터 — 고르지 않고 오류, 아무것도 안 바뀐다.
    let base = temp_root("legacy-conflict");
    let old = legacy_root(&base);
    let paths = Paths::under(base.join("coworkAgent"));
    paths.ensure().unwrap();
    std::fs::write(paths.identity_file(), b"new key").unwrap();
    assert!(paths.adopt_legacy(&old).is_err());
    assert_eq!(std::fs::read(old.join("identity.key")).unwrap(), b"key");
    assert_eq!(std::fs::read(paths.identity_file()).unwrap(), b"new key");
    // 옛 앱 실행 중(옛 잠금을 쥠) — 아무것도 안 바뀐다.
    let base = temp_root("legacy-running");
    let old = legacy_root(&base);
    let held = an_core::instance::InstanceLock::acquire(&old.join("instance.lock")).unwrap();
    assert!(matches!(held, an_core::instance::Acquired::Primary(_)));
    let paths = Paths::under(base.join("coworkAgent"));
    let err = paths.adopt_legacy(&old).unwrap_err();
    assert!(err.to_string().contains("실행 중"), "{err}");
    assert!(old.join("agentNetwork.db").exists() && !paths.db_file().exists());
    drop(held);
    assert!(paths.adopt_legacy(&old).unwrap(), "끄면 옮긴다");
}

/// 상위 한 단계 읽기(#05-2)로 여는 폴더 — 보통은 바로 위, 드라이브 루트 · 홈 · 데이터 루트를 품는 위는 `None`.
#[cfg(windows)]
#[test]
fn parent_read_dir_guards() {
    use an_core::paths::parent_read_dir;
    let root = temp_root("parent-read");
    let work = root.join("proj").join("work");
    std::fs::create_dir_all(&work).unwrap();
    assert_eq!(parent_read_dir(&work), Some(root.join("proj")), "바로 위");
    assert_eq!(parent_read_dir(&work.join("..").join("work")), Some(root.join("proj")), "`..` 정리");
    assert_eq!(parent_read_dir(std::path::Path::new("C:\\")), None, "드라이브 루트 폴더 — 위 없음");
    assert_eq!(parent_read_dir(std::path::Path::new("C:\\Windows")), None, "위가 드라이브 루트");
    let home = dirs::home_dir().unwrap();
    assert_eq!(parent_read_dir(&home.join("proj")), None, "위가 사용자 홈");
    let data = an_core::paths::protected_roots()[0].clone();
    let sibling = data.parent().unwrap().join("other-app");
    assert_eq!(parent_read_dir(&sibling), None, "위가 데이터 루트를 품음");
    std::fs::remove_dir_all(&root).unwrap();
}

/// 31: 에이전트 아이콘 — 있던 에이전트는 세트 안 아이콘을 하나씩, 세트 크기까지는 겹치지 않게. 새 에이전트도 세트 안.
#[test]
fn schema31_agent_icon() {
    use an_core::agents;
    let root = temp_root("schema31");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    {
        let conn = db::open(&paths.db_file()).unwrap();
        conn.execute_batch("ALTER TABLE agents DROP COLUMN icon; PRAGMA user_version = 30;").unwrap();
        for i in 1..=12 {
            conn.execute(
                "INSERT INTO agents (id, name, folder, tools, prompt, created_at) VALUES (?1, ?2, '/o', 'Read', '', 0)",
                rusqlite::params![i, format!("a{i}")],
            )
            .unwrap();
        }
    }
    let conn = db::open(&paths.db_file()).unwrap();
    assert_eq!(db::user_version(&conn).unwrap(), db::SCHEMA_VERSION);
    let all = agents::list(&conn).unwrap();
    assert_eq!(all.len(), 12);
    let icons: std::collections::BTreeSet<&str> = all.iter().map(|a| a.icon.as_str()).collect();
    assert!(all.iter().all(|a| agents::ICONS.contains(&a.icon.as_str())), "세트 안: {icons:?}");
    assert_eq!(icons.len(), 12, "세트 크기 이하에서는 겹치지 않는다");
    // 새 에이전트 — 세트를 다 쓸 때까지 겹치지 않고, 다 쓰면 한 바퀴 더(세트 안).
    for i in 13..=16 {
        agents::add(&conn, &format!("a{i}"), "/n", "").unwrap();
    }
    let all = agents::list(&conn).unwrap();
    let icons: std::collections::BTreeSet<&str> = all.iter().map(|a| a.icon.as_str()).collect();
    assert_eq!(icons.len(), 16, "16개 모두 한 번씩");
    let extra = agents::add(&conn, "a17", "/n", "").unwrap();
    assert!(agents::ICONS.contains(&extra.icon.as_str()));
}

/// 아이콘만 바꾸면 세대(`uid`) · 세션 그대로 — 실행에 닿지 않는다.
#[test]
fn agent_icon_keeps_uid() {
    use an_core::{agents, chat};
    let root = temp_root("agent_icon_uid");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    let conn = db::open(&paths.db_file()).unwrap();
    let a = agents::add(&conn, "lint", "/l", "").unwrap();
    conn.execute_batch(
        "INSERT INTO peers (id, spki, name, host, addr, round, created_at) VALUES (1, x'01', 'p', 'h', '1.2.3.4:1', 'r', 0);
         INSERT INTO conversations (id, uuid, peer_id, agent, dir, session, created_at) VALUES (1, 'c1', 1, 'lint', 'in', 's1', 0);",
    )
    .unwrap();
    let other = agents::ICONS.iter().find(|k| **k != a.icon).unwrap();
    agents::set_icon(&conn, a.id, other).unwrap();
    let now = agents::by_id(&conn, a.id).unwrap().unwrap();
    assert_eq!((now.icon.as_str(), now.uid.as_str()), (*other, a.uid.as_str()), "아이콘만 바꾸면 세대 그대로");
    assert_eq!(chat::by_id(&conn, 1).unwrap().unwrap().session.as_deref(), Some("s1"), "세션 그대로");
}

/// 상대가 보낸 아이콘 — 세트 안 열쇠는 그대로.
#[test]
fn agents_icons_valid_kept() {
    let names = vec!["a".to_string(), "b".to_string()];
    let icons = vec!["ai_01".to_string(), "".to_string()];
    assert_eq!(an_core::agents::clean_remote_icons(&names, &icons), icons);
}

/// 상대가 보낸 아이콘 — 세트 밖 열쇠(경로 · 클래스 조각 포함)는 그 칸만 빈 문자열.
#[test]
fn agents_icons_unknown_key_blank() {
    let names = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    let icons = vec!["../x".to_string(), "ai_02".to_string(), "ai_01\" onerror=x".to_string()];
    assert_eq!(an_core::agents::clean_remote_icons(&names, &icons), ["", "ai_02", ""]);
}

/// 상대가 보낸 아이콘 — 이름과 길이가 다르면(이전 버전 = 빈 배열 포함) 전부 빈 문자열.
#[test]
fn agents_icons_length_mismatch_blank() {
    let names = vec!["a".to_string(), "b".to_string()];
    assert_eq!(an_core::agents::clean_remote_icons(&names, &[]), ["", ""]);
    assert_eq!(an_core::agents::clean_remote_icons(&names, &["owl".to_string()]), ["", ""]);
}

/// 흰색(투명 바탕) — 색 목록 끝 · 타일 색 검사가 받음 · 상대 · 그룹 처음 무작위 색에는 없음(여섯 중).
#[test]
fn icon_color_white() {
    use an_core::{agents::ICON_COLORS, groups, peers, run_opts};
    assert_eq!(ICON_COLORS.len(), 7);
    assert_eq!(ICON_COLORS[6], "white");
    assert_eq!(ICON_COLORS[0], "agent-tile", "기본은 그대로");
    assert_eq!(run_opts::clean_tile_color("white"), Ok("white".to_string()));
    assert!(run_opts::clean_tile_color("White").is_err() && run_opts::clean_tile_color("transparent").is_err());
    let root = temp_root("icon_white");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    let conn = db::open(&paths.db_file()).unwrap();
    for i in 0..60u8 {
        let p = peers::upsert(&conn, &[20, i], "n", "h", "1.2.3.4:9", "r").unwrap();
        assert!(ICON_COLORS[..6].contains(&p.color.as_str()), "처음 색은 흰색 아님: {}", p.color);
        let g = groups::add(&conn, &format!("w{i}")).unwrap();
        assert!(ICON_COLORS[..6].contains(&g.color.as_str()), "처음 색은 흰색 아님: {}", g.color);
    }
    assert!(peers::set_color(&conn, 1, "white").unwrap());
    assert_eq!(peers::by_id(&conn, 1).unwrap().unwrap().color, "white", "고르면 저장");
}

/// 상대가 보낸 옛 동물 열쇠(이전 버전) — 세트 밖이라 빈 문자열(로봇).
#[test]
fn agents_icons_old_animal_blank() {
    let names = vec!["a".to_string(), "b".to_string()];
    let icons = vec!["owl".to_string(), "ai_05".to_string()];
    assert_eq!(an_core::agents::clean_remote_icons(&names, &icons), ["", "ai_05"]);
}

/// 에이전트 세트 = AI 캐릭터 `ai_01` ~ `ai_16` — 새 등록은 그 안에서 16개까지 겹치지 않는다.
#[test]
fn agent_icon_set_ai() {
    use an_core::agents;
    let want: Vec<String> = (1..=16).map(|i| format!("ai_{i:02}")).collect();
    assert_eq!(agents::ICONS.to_vec(), want);
    let root = temp_root("icon_ai");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    let conn = db::open(&paths.db_file()).unwrap();
    let mut seen = std::collections::BTreeSet::new();
    for i in 0..16 {
        let a = agents::add(&conn, &format!("n{i}"), "/n", "").unwrap();
        assert!(agents::ICONS.contains(&a.icon.as_str()), "{}", a.icon);
        seen.insert(a.icon);
    }
    assert_eq!(seen.len(), 16);
}

/// 32: 세트 교체 — 세트 밖 에이전트 아이콘(옛 동물 · 빈 값) → AI 캐릭터(16 까지 겹침 없음 · 세대 그대로), 세트 밖 타일 내장 그림(옛 장비 `set:`) → 사람 캐릭터(겹침 없음),
/// 올린 그림 · 그림 없음 · 이미 새 세트인 값은 그대로, 업그레이드 전 사본이 남는다.
#[test]
fn schema32_icon_reassign() {
    use an_core::{agents, groups, peers, run_opts, settings};
    let root = temp_root("schema32");
    let paths = Paths::under(&root);
    paths.ensure().unwrap();
    let png = format!("{}AAAA", run_opts::ICON_PREFIX);
    let uids: Vec<String>;
    {
        let conn = db::open(&paths.db_file()).unwrap();
        for i in 1..=20i64 {
            let icon = if i == 20 { "".to_string() } else { ["bear", "owl", "whale", "zebra"][(i % 4) as usize].to_string() };
            conn.execute(
                "INSERT INTO agents (id, name, folder, tools, prompt, created_at, uid, icon) VALUES (?1, ?2, '/o', 'Read', '', 0, ?3, ?4)",
                rusqlite::params![i, format!("a{i}"), format!("u{i}"), icon],
            )
            .unwrap();
        }
        for (id, icon) in [(1i64, Some("set:laptop")), (2, Some("set:gear")), (3, Some("set:robot")), (4, Some(png.as_str())), (5, None), (6, Some("set:user_07"))] {
            conn.execute(
                "INSERT INTO peers (id, spki, name, host, addr, round, created_at, icon) VALUES (?1, ?2, 'p', 'h', '1.2.3.4:1', 'r', 0, ?3)",
                rusqlite::params![id, vec![id as u8], icon],
            )
            .unwrap();
        }
        for (id, icon) in [(1i64, "set:toolbox"), (2, "set:wrench")] {
            conn.execute("INSERT INTO groups (id, name, pos, icon) VALUES (?1, ?2, ?1, ?3)", rusqlite::params![id, format!("g{id}"), icon]).unwrap();
        }
        settings::set(&conn, run_opts::ME_ICON_KEY, "set:gear").unwrap();
        uids = (1..=20).map(|i| format!("u{i}")).collect();
        conn.execute_batch("PRAGMA user_version = 31;").unwrap();
    }
    let conn = db::open(&paths.db_file()).unwrap();
    assert_eq!(db::user_version(&conn).unwrap(), db::SCHEMA_VERSION);
    assert!(db::backup_path(&paths.db_file(), 31).exists(), "업그레이드 전 사본");
    let all = agents::list(&conn).unwrap();
    assert!(all.iter().all(|a| agents::ICONS.contains(&a.icon.as_str())), "모두 AI 캐릭터");
    let first16: std::collections::BTreeSet<&str> = all[..16].iter().map(|a| a.icon.as_str()).collect();
    assert_eq!(first16.len(), 16, "16 까지 겹침 없음");
    assert_eq!(all.iter().map(|a| a.uid.clone()).collect::<Vec<_>>(), uids, "세대 그대로");
    let me = settings::get(&conn, run_opts::ME_ICON_KEY).unwrap().unwrap();
    let p = |id| peers::by_id(&conn, id).unwrap().unwrap().icon;
    let g = |id| groups::by_id(&conn, id).unwrap().unwrap().icon;
    let moved = vec![me.clone(), p(1).unwrap(), p(2).unwrap(), p(3).unwrap(), g(1).unwrap(), g(2).unwrap()];
    for v in &moved {
        assert!(v.strip_prefix("set:").is_some_and(|k| run_opts::TILE_ICONS.contains(&k)), "사람 캐릭터: {v}");
    }
    let distinct: std::collections::BTreeSet<&str> = moved.iter().map(|s| s.as_str()).chain(["set:user_07"]).collect();
    assert_eq!(distinct.len(), 7, "이미 쓰인 user_07 포함 겹침 없음");
    assert_eq!(p(4).as_deref(), Some(png.as_str()), "올린 그림 그대로");
    assert_eq!(p(5), None, "그림 없음 그대로");
    assert_eq!(p(6).as_deref(), Some("set:user_07"), "새 세트 값 그대로");
}
