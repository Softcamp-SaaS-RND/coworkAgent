use rusqlite::OptionalExtension;
pub use rusqlite::{Connection, Error};
use std::path::Path;

pub const SCHEMA_VERSION: i64 = 36;

/// DB 오류를 `io::Error` 로 — 상위 크레이트가 `map_err(db_err)` 로 쓴다(`Error` 는 rusqlite 것이라 `From` 을 구현할 수 없다).
pub fn db_err(e: Error) -> std::io::Error {
    std::io::Error::other(e)
}

/// 쓰기 트랜잭션 — `BEGIN IMMEDIATE`. 읽고 나서 쓰는 지연(deferred) 트랜잭션은 다른 연결(피어 노드 · 알림)이 쓰는 중이면 잠금을 올리지 못해
/// `busy_timeout` 을 기다리지 않고 바로 `database is locked` 로 실패한다(SQLite 교착 회피) — 처음부터 쓰기 잠금을 잡아 기다린다.
pub fn write_tx(conn: &Connection) -> rusqlite::Result<rusqlite::Transaction<'_>> {
    rusqlite::Transaction::new_unchecked(conn, rusqlite::TransactionBehavior::Immediate)
}

/// DB 를 열고 스키마를 `SCHEMA_VERSION` 으로 올린다. 이 실행 파일보다 새 스키마면 열지 않는다.
pub fn open(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    // 같은 파일을 여러 연결(피어 노드 · 알림 · 대화)이 쓴다 — 잠금이 풀릴 때까지 잠깐 기다린다.
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    let v = user_version(&conn)?;
    if v > SCHEMA_VERSION {
        return Err(rusqlite::Error::InvalidParameterName(format!(
            "DB 스키마 {v} 가 이 실행 파일({SCHEMA_VERSION})보다 새롭다"
        )));
    }
    // 스키마를 올리기 전에 지금 DB 를 떠 둔다 — 새 버전에 문제가 있으면 이전 실행 파일로 돌아가 이 파일로 바꿔 쓴다
    // (이전 실행 파일은 더 새 스키마를 열지 않는다). 같은 버전 사본이 이미 있으면 그대로 둔다.
    if (1..SCHEMA_VERSION).contains(&v) {
        backup_before_migration(&conn, path, v)?;
    }
    if v < 2 {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS peers (
                id INTEGER PRIMARY KEY,
                spki BLOB NOT NULL UNIQUE,
                name TEXT NOT NULL,
                host TEXT NOT NULL,
                addr TEXT NOT NULL,
                my_ok INTEGER NOT NULL DEFAULT 0,
                their_ok INTEGER NOT NULL DEFAULT 0,
                round TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL
            );
            PRAGMA user_version = 2;",
        )?;
    }
    if v < 3 {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
            PRAGMA user_version = 3;",
        )?;
    }
    if v < 4 {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS agents (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL UNIQUE,
                folder TEXT NOT NULL,
                tools TEXT NOT NULL,
                prompt TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS conversations (
                id INTEGER PRIMARY KEY,
                uuid TEXT NOT NULL UNIQUE,
                peer_id INTEGER NOT NULL,
                agent TEXT NOT NULL,
                dir TEXT NOT NULL,
                session TEXT,
                created_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS messages (
                id INTEGER PRIMARY KEY,
                uuid TEXT NOT NULL UNIQUE,
                conversation_id INTEGER NOT NULL,
                author TEXT NOT NULL,
                text TEXT NOT NULL,
                state TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );
            PRAGMA user_version = 4;",
        )?;
    }
    if v < 5 {
        // 열 추가 · 버전 갱신을 한 트랜잭션으로 — 중간에 끊겨도 반쯤 오른 스키마가 남지 않는다. 이미 있는 열은 건너뛴다.
        let tx = conn.unchecked_transaction()?;
        for col in ["reply_to", "turns", "duration_ms"] {
            if !has_column(&tx, "messages", col)? {
                tx.execute_batch(&format!("ALTER TABLE messages ADD COLUMN {col} INTEGER;"))?;
            }
        }
        tx.execute_batch("PRAGMA user_version = 5;")?;
        tx.commit()?;
    }
    if v < 6 {
        // 양쪽 발화 — 이 PC 에서 쓴 글인가(`mine`) · 실행 요청인가(`exec`) · 양쪽 공통 순서(`lc`, 램포트 시계).
        // 이전 이력은 방향 · id 로 채운다.
        let tx = conn.unchecked_transaction()?;
        for col in ["mine", "exec", "lc"] {
            if !has_column(&tx, "messages", col)? {
                tx.execute_batch(&format!("ALTER TABLE messages ADD COLUMN {col} INTEGER;"))?;
            }
        }
        tx.execute_batch(&format!(
            "UPDATE messages SET mine = {MINE_BY_DIR}, exec = (author = 'human') WHERE mine IS NULL OR exec IS NULL;
             UPDATE messages SET lc = id WHERE lc IS NULL;
             PRAGMA user_version = 6;"
        ))?;
        tx.commit()?;
    }
    if v < 7 {
        // 자동 왕복 — 연 쪽: 내 에이전트 · 상한 · 지금 왕복 · 켜짐, 받은 쪽: 에이전트발 실행 요청 거절.
        let tx = conn.unchecked_transaction()?;
        for (col, ty) in [
            ("relay_agent", "TEXT"),
            ("relay_cap", "INTEGER"),
            ("relay_count", "INTEGER"),
            ("relay_on", "INTEGER"),
            ("relay_blocked", "INTEGER"),
        ] {
            if !has_column(&tx, "conversations", col)? {
                tx.execute_batch(&format!("ALTER TABLE conversations ADD COLUMN {col} {ty};"))?;
            }
        }
        tx.execute_batch("PRAGMA user_version = 7;")?;
        tx.commit()?;
    }
    if v < 8 {
        // 글의 출처 — `cli` = 사용자 AI 에이전트가 CLI 로 쓴 글, NULL = 웹UI(사람).
        let tx = conn.unchecked_transaction()?;
        if !has_column(&tx, "messages", "via")? {
            tx.execute_batch("ALTER TABLE messages ADD COLUMN via TEXT;")?;
        }
        tx.execute_batch("PRAGMA user_version = 8;")?;
        tx.commit()?;
    }
    if v < 9 {
        // 그룹(피어 · 에이전트) · 상대별 실행 덮어쓰기(model · effort, NULL = 전역 기본값).
        let tx = conn.unchecked_transaction()?;
        for (table, col) in [
            ("peers", "grp"),
            ("peers", "model"),
            ("peers", "effort"),
            ("agents", "grp"),
        ] {
            if !has_column(&tx, table, col)? {
                tx.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {col} TEXT;"))?;
            }
        }
        tx.execute_batch("PRAGMA user_version = 9;")?;
        tx.commit()?;
    }
    if v < 10 {
        // 이 PC 에서 붙이는 표시 — 대화 제목(NULL = 첫 사람 글 앞부분) · 상대 표시 이름(별칭) · 타일 아이콘(PNG data URL).
        let tx = conn.unchecked_transaction()?;
        for (table, col) in [
            ("conversations", "title"),
            ("peers", "alias"),
            ("peers", "icon"),
        ] {
            if !has_column(&tx, table, col)? {
                tx.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {col} TEXT;"))?;
            }
        }
        tx.execute_batch("PRAGMA user_version = 10;")?;
        tx.commit()?;
    }
    if v < 11 {
        // 이 PC 의 작업 화면 — ★ · 읽은 마지막 글 · 저장 · 답의 실행 옵션 · 내 활동을 본 마지막 글 · 기록 id · 자동 왕복 시작/끝 기록
        // (+ 내 글이 실패로 바뀐 순간 — `message_id`) · 대화별 글 · 기록 색인(5초 새로 고침의 대화 목록 · 안 읽음 · 내 활동이 표 전체를 훑지 않게).
        // 이전 대화는 다 읽은 것, 이전 활동은 본 것으로 둔다.
        let tx = conn.unchecked_transaction()?;
        for (table, col, ty) in [
            ("conversations", "starred_at", "INTEGER"),
            ("conversations", "read_id", "INTEGER"),
            ("messages", "saved_at", "INTEGER"),
            ("messages", "model", "TEXT"),
            ("messages", "effort", "TEXT"),
            ("peers", "activity_seen_msg", "INTEGER"),
            ("peers", "activity_seen_event", "INTEGER"),
        ] {
            if !has_column(&tx, table, col)? {
                tx.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {col} {ty};"))?;
            }
        }
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS relay_events (
               id INTEGER PRIMARY KEY,
               conversation_id INTEGER NOT NULL,
               kind TEXT NOT NULL,
               detail TEXT NOT NULL DEFAULT '',
               created_at INTEGER NOT NULL,
               message_id INTEGER
             );
             CREATE INDEX IF NOT EXISTS messages_by_conv ON messages(conversation_id);
             CREATE INDEX IF NOT EXISTS relay_events_by_conv ON relay_events(conversation_id);
             CREATE INDEX IF NOT EXISTS relay_events_by_message ON relay_events(message_id);
             UPDATE conversations SET read_id = (SELECT max(m.id) FROM messages m WHERE m.conversation_id = conversations.id)
               WHERE read_id IS NULL;
             UPDATE peers SET activity_seen_msg = (SELECT coalesce(max(id), 0) FROM messages),
               activity_seen_event = (SELECT coalesce(max(id), 0) FROM relay_events)
               WHERE activity_seen_msg IS NULL;
             PRAGMA user_version = 11;",
        )?;
        tx.commit()?;
    }
    if v < 12 {
        // 상대에게 보이는 동작(집중 · 질의/요청 · 멘션) — 글: 요청(건의, NULL · 0 = 질의) · 완료 표시 시각 · 멘션한 에이전트(NULL = 대화
        // 에이전트) · 상대가 거절한 코드, 상대: 마지막 `Pong` 시각 · 그때의 집중, 멘션한 에이전트의 Claude 세션(대화 에이전트는
        // `conversations.session` 그대로).
        let tx = conn.unchecked_transaction()?;
        for (table, col, ty) in [
            ("messages", "request", "INTEGER"),
            ("messages", "done_at", "INTEGER"),
            ("messages", "agent", "TEXT"),
            ("messages", "refused", "TEXT"),
            ("peers", "seen_at", "INTEGER"),
            ("peers", "focus", "INTEGER"),
            ("agents", "uid", "TEXT"),
        ] {
            if !has_column(&tx, table, col)? {
                tx.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {col} {ty};"))?;
            }
        }
        // 에이전트 세대 — 끝난 실행이 지워졌다 다시 등록된(또는 폴더가 바뀐) 에이전트에 옛 세션을 남기지 않게.
        tx.execute_batch(
            "UPDATE agents SET uid = lower(hex(randomblob(16))) WHERE uid IS NULL;
             CREATE TABLE IF NOT EXISTS agent_sessions (
               conversation_id INTEGER NOT NULL,
               agent TEXT NOT NULL,
               session TEXT NOT NULL,
               PRIMARY KEY (conversation_id, agent)
             );
             PRAGMA user_version = 12;",
        )?;
        tx.commit()?;
    }
    if v < 13 {
        // 보내는 쪽 보관: 상대에게 가는 대화 프레임을 먼저 적고 상대별 줄이 ack 까지 다시 보낸다. CLI 트랜잭션(중복 키 · 이어 받기 ·
        // 닿지 않음 판정).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS outbox (
                id INTEGER PRIMARY KEY,
                peer_id INTEGER NOT NULL,
                conv_id INTEGER,
                msg_id INTEGER,
                kind TEXT NOT NULL,
                frame TEXT NOT NULL,
                key TEXT,
                state TEXT NOT NULL DEFAULT 'pending',
                tries INTEGER NOT NULL DEFAULT 0,
                waited INTEGER NOT NULL DEFAULT 0,
                next_at INTEGER NOT NULL DEFAULT 0,
                last_try INTEGER,
                last_error TEXT,
                created_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS outbox_peer ON outbox (peer_id, state, id);
            CREATE TABLE IF NOT EXISTS cli_tx (
                id INTEGER PRIMARY KEY,
                key TEXT UNIQUE,
                message_id INTEGER NOT NULL,
                created_at INTEGER NOT NULL,
                asked_at INTEGER,
                unreachable_since INTEGER,
                stalled_at INTEGER
            );
            PRAGMA user_version = 13;",
        )?;
    }
    if v < 14 {
        // 요청 목록: 요청 글의 상태(`wait` · `accepted` · `rejected` · `done`) · 메모 · 바꾼 시각 — 완료 표시(`done_at`)는 `done` 으로 옮기고
        // 열은 읽지 않는다. 모델은 목록(`run_opts::MODELS`) 밖 값을 지운다(기본값). 아직 못 보낸 옛 완료 알림(`Request::Done`) 행은 같은 자리 · 순서 그대로
        // `ReqState` 프레임(완료 → `done`, 취소 → `wait`)으로 바꾸고 그 요청 글에 잇는다 — 요청자가 꺼져 있는 동안 바꾼 상태를 잃지 않게.
        let tx = conn.unchecked_transaction()?;
        for (col, ty) in [
            ("req_state", "TEXT"),
            ("req_note", "TEXT"),
            ("req_at", "INTEGER"),
        ] {
            if !has_column(&tx, "messages", col)? {
                tx.execute_batch(&format!("ALTER TABLE messages ADD COLUMN {col} {ty};"))?;
            }
        }
        tx.execute_batch(
            "UPDATE messages SET req_state = CASE WHEN done_at IS NOT NULL THEN 'done' ELSE 'wait' END, req_at = done_at
             WHERE request = 1 AND req_state IS NULL;
             DELETE FROM settings WHERE key = 'claude_model' AND value NOT IN ('opus', 'sonnet', 'haiku');
             UPDATE peers SET model = NULL WHERE model NOT IN ('opus', 'sonnet', 'haiku');
             UPDATE outbox SET kind = 'req_state',
               msg_id = (SELECT m.id FROM messages m WHERE m.uuid = json_extract(outbox.frame, '$.msg')),
               frame = json_object('type', 'req_state', 'conv', json_extract(frame, '$.conv'), 'msg', json_extract(frame, '$.msg'),
                 'state', CASE WHEN json_extract(frame, '$.done') THEN 'done' ELSE 'wait' END, 'note', NULL)
             WHERE kind = 'done';
             PRAGMA user_version = 14;",
        )?;
        tx.commit()?;
    }
    if v < 15 {
        // 이력 정리: 내 사람 글을 편집한 시각 — "(편집됨)" 표시.
        let tx = conn.unchecked_transaction()?;
        if !has_column(&tx, "messages", "edited_at")? {
            tx.execute_batch("ALTER TABLE messages ADD COLUMN edited_at INTEGER;")?;
        }
        tx.execute_batch("PRAGMA user_version = 15;")?;
        tx.commit()?;
    }
    if v < 16 {
        // 레일 그룹 · 손으로 놓는 순서: 그룹(이 PC 에만) · 소속, 상대 · 대화 자리. 첫 자리 = 지금 보이는 순서(상대 = id 순, 대화 = 최근 활동순).
        // 외래 키는 켜지 않는다(이 DB 기본) — 그룹을 지울 때 소속은 `groups::remove` 가 함께 지운다.
        let tx = conn.unchecked_transaction()?;
        for table in ["peers", "conversations"] {
            if !has_column(&tx, table, "pos")? {
                tx.execute_batch(&format!(
                    "ALTER TABLE {table} ADD COLUMN pos INTEGER NOT NULL DEFAULT 0;"
                ))?;
            }
        }
        tx.execute_batch(
            "UPDATE peers SET pos = (SELECT count(*) FROM peers p WHERE p.id < peers.id);
             UPDATE conversations SET pos = (SELECT r.n FROM (
               SELECT c.id, row_number() OVER (
                 ORDER BY coalesce((SELECT max(created_at) FROM messages WHERE conversation_id = c.id), c.created_at) DESC,
                   coalesce((SELECT max(id) FROM messages WHERE conversation_id = c.id), 0) DESC, c.id DESC) - 1 AS n
               FROM conversations c) r WHERE r.id = conversations.id);
             CREATE TABLE IF NOT EXISTS groups (
               id INTEGER PRIMARY KEY AUTOINCREMENT,
               name TEXT NOT NULL UNIQUE,
               icon TEXT,
               pos INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS group_convs (
               group_id INTEGER NOT NULL,
               conversation_id INTEGER NOT NULL,
               PRIMARY KEY (group_id, conversation_id)
             );
             CREATE INDEX IF NOT EXISTS group_convs_conv ON group_convs(conversation_id);
             PRAGMA user_version = 16;",
        )?;
        tx.commit()?;
    }
    if v < 17 {
        // 상대 번호를 다시 쓰지 않는다: 가장 큰 번호의 상대를 지우면 다음 상대가 그 번호를 받아 남은 대화 · 보낼 글이 새 상대에
        // 붙는다. SQLite 는 AUTOINCREMENT 를 제자리에서 못 붙인다 — 지금 정의(뒤에 붙인 열 포함)로 새 표 → 번호째 복사 → 옛 표 지움 → 이름 바꿈.
        // 순번 시작 = 지운 상대가 남긴 대화 · 보낼 글 번호까지(이미 지운 상대의 번호도 다시 쓰지 않는다). 외래 키는 꺼져 있다(이 DB 기본).
        let tx = conn.unchecked_transaction()?;
        let sql: String = tx.query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'peers'",
            [],
            |r| r.get(0),
        )?;
        if !sql.contains("AUTOINCREMENT") {
            // 이름 바꾸기를 거친 표의 정의는 `CREATE TABLE "peers"` 로 남는다 — 두 꼴 모두.
            let new = sql
                .replacen("CREATE TABLE \"peers\"", "CREATE TABLE peers", 1)
                .replacen("CREATE TABLE peers", "CREATE TABLE peers_new", 1)
                .replacen(
                    "id INTEGER PRIMARY KEY",
                    "id INTEGER PRIMARY KEY AUTOINCREMENT",
                    1,
                );
            if !new.contains("CREATE TABLE peers_new") || !new.contains("AUTOINCREMENT") {
                return Err(rusqlite::Error::InvalidParameterName(format!(
                    "스키마 17 — peers 정의를 알 수 없다: {sql}"
                )));
            }
            tx.execute_batch(&format!(
                "{new};
                 INSERT INTO peers_new SELECT * FROM peers;
                 DROP TABLE peers;
                 ALTER TABLE peers_new RENAME TO peers;"
            ))?;
        }
        // 접힘 설정 열쇠(`{화면}:{상대 번호}`)의 번호도 — 대화 없이 지운 상대의 남은 흔적이다(남은 접힘이 새 상대에 붙지 않게).
        // 흔적이 하나도 없는 지운 번호는 되살릴 수 없다 — 붙을 데이터도 없다.
        let folded = crate::run_opts::folded(&tx)?
            .iter()
            .filter_map(|k| k.split_once(':')?.1.parse::<i64>().ok())
            .max()
            .unwrap_or(0);
        tx.execute("DELETE FROM sqlite_sequence WHERE name = 'peers'", [])?;
        tx.execute(
            "INSERT INTO sqlite_sequence (name, seq) VALUES ('peers', max(
               (SELECT coalesce(max(id), 0) FROM peers),
               (SELECT coalesce(max(peer_id), 0) FROM conversations),
               (SELECT coalesce(max(peer_id), 0) FROM outbox),
               ?1))",
            [folded],
        )?;
        tx.execute_batch("PRAGMA user_version = 17;")?;
        tx.commit()?;
    }
    if v < 18 {
        // 상대 단위 그룹: 그룹에 상대를 넣으면 그 상대의 대화(뒤에 생긴 것도)가 그 그룹에 보인다. 옛 자유 입력 그룹(`peers.grp`)은 같은 이름
        // 레일 그룹으로 옮긴다(없으면 만든다 — 이름은 `groups::fit_name`). `agents.grp` 는 읽지 않는다(열은 그대로 둔다).
        let tx = conn.unchecked_transaction()?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS group_peers (
               group_id INTEGER NOT NULL,
               peer_id INTEGER NOT NULL,
               PRIMARY KEY (group_id, peer_id)
             );
             CREATE INDEX IF NOT EXISTS group_peers_peer ON group_peers(peer_id);",
        )?;
        let old: Vec<(i64, String)> = tx
            .prepare("SELECT id, grp FROM peers WHERE grp IS NOT NULL ORDER BY pos, id")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        for (peer, grp) in old {
            let Some(name) = crate::groups::fit_name(&grp) else {
                continue;
            };
            let found: Option<i64> = tx
                .query_row("SELECT id FROM groups WHERE name = ?1", [&name], |r| {
                    r.get(0)
                })
                .optional()?;
            // 그 때 표(색 열은 29)에 직접 넣는다 — `groups::add` 는 지금 표를 가정한다.
            let id = match found {
                Some(id) => id,
                None => {
                    tx.execute(
                        "INSERT INTO groups (name, pos) VALUES (?1, (SELECT coalesce(max(pos), -1) + 1 FROM groups))",
                        [&name],
                    )?;
                    tx.last_insert_rowid()
                }
            };
            tx.execute(
                "INSERT OR IGNORE INTO group_peers (group_id, peer_id) VALUES (?1, ?2)",
                rusqlite::params![id, peer],
            )?;
        }
        tx.execute_batch("PRAGMA user_version = 18;")?;
        tx.commit()?;
    }
    if v < 19 {
        // 컨텍스트: 답의 창 사용량(`ctx_tokens`) · 압축 · 비우기 구분선 글(`author = 'context'`, `ctx_op`) · 압축 요약(다음 새 세션 첫 실행에 한 번 —
        // `agent` 빈 글자 = 대화 에이전트).
        let tx = conn.unchecked_transaction()?;
        for (col, ty) in [("ctx_tokens", "INTEGER"), ("ctx_op", "TEXT")] {
            if !has_column(&tx, "messages", col)? {
                tx.execute_batch(&format!("ALTER TABLE messages ADD COLUMN {col} {ty};"))?;
            }
        }
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS ctx_seeds (
               conversation_id INTEGER NOT NULL,
               agent TEXT NOT NULL,
               text TEXT NOT NULL,
               PRIMARY KEY (conversation_id, agent)
             );
             PRAGMA user_version = 19;",
        )?;
        tx.commit()?;
    }
    if v < 20 {
        // 공유 대화: 대화를 가진 PC — 관람자 · 보낸 마지막 글 id(`shares`), 관람자 PC — 사본(`dir = 'shared'`)의 원 상대 이름 · 원 방향 ·
        // 빠짐(`share_ended`) · A 쪽 글(`messages.owner`), 원 상대 PC — 그 대화의 관람자 수(`watchers`).
        let tx = conn.unchecked_transaction()?;
        for (table, col, ty) in [
            ("conversations", "share_other", "TEXT"),
            ("conversations", "share_dir", "TEXT"),
            ("conversations", "share_ended", "INTEGER"),
            ("conversations", "watchers", "INTEGER"),
            ("messages", "owner", "INTEGER"),
        ] {
            if !has_column(&tx, table, col)? {
                tx.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {col} {ty};"))?;
            }
        }
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS shares (
               conversation_id INTEGER NOT NULL,
               peer_id INTEGER NOT NULL,
               sent_upto INTEGER NOT NULL DEFAULT 0,
               created_at INTEGER NOT NULL,
               PRIMARY KEY (conversation_id, peer_id)
             );
             PRAGMA user_version = 20;",
        )?;
        tx.commit()?;
    }
    if v < 21 {
        // 대화 나가기 · 삭제: 대화 번호를 다시 쓰지 않는다(지운 가장 큰 번호를 새 대화가 받아 남은 딸린 행 · 표시가 붙지 않게 — 스키마 17
        // `peers` 와 같은 방법), 내가 · 상대가 나간 시각, 지운 대화의 묘비(같은 uuid 로 온 글이 대화를 되살리지 않게). 그룹 = 대화만 —
        // 상대 단위 소속은 그 상대의 지금 대화를 하나씩 넣어 옮기고 표를 지운다(뒤에 생긴 대화는 들어오지 않는다).
        let tx = conn.unchecked_transaction()?;
        let sql: String = tx.query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'conversations'",
            [],
            |r| r.get(0),
        )?;
        if !sql.contains("AUTOINCREMENT") {
            let new = sql
                .replacen(
                    "CREATE TABLE \"conversations\"",
                    "CREATE TABLE conversations",
                    1,
                )
                .replacen(
                    "CREATE TABLE conversations",
                    "CREATE TABLE conversations_new",
                    1,
                )
                .replacen(
                    "id INTEGER PRIMARY KEY",
                    "id INTEGER PRIMARY KEY AUTOINCREMENT",
                    1,
                );
            if !new.contains("CREATE TABLE conversations_new") || !new.contains("AUTOINCREMENT") {
                return Err(rusqlite::Error::InvalidParameterName(format!(
                    "스키마 21 — conversations 정의를 알 수 없다: {sql}"
                )));
            }
            tx.execute_batch(&format!(
                "{new};
                 INSERT INTO conversations_new SELECT * FROM conversations;
                 DROP TABLE conversations;
                 ALTER TABLE conversations_new RENAME TO conversations;"
            ))?;
        }
        // 순번 시작 = 지금 대화 · 딸린 행이 가리키는 가장 큰 번호(이미 지운 대화의 남은 흔적도 다시 쓰지 않는다).
        tx.execute(
            "DELETE FROM sqlite_sequence WHERE name = 'conversations'",
            [],
        )?;
        tx.execute(
            "INSERT INTO sqlite_sequence (name, seq) VALUES ('conversations', max(
               (SELECT coalesce(max(id), 0) FROM conversations),
               (SELECT coalesce(max(conversation_id), 0) FROM messages),
               (SELECT coalesce(max(conversation_id), 0) FROM relay_events),
               (SELECT coalesce(max(conversation_id), 0) FROM agent_sessions),
               (SELECT coalesce(max(conversation_id), 0) FROM ctx_seeds),
               (SELECT coalesce(max(conversation_id), 0) FROM group_convs),
               (SELECT coalesce(max(conversation_id), 0) FROM shares),
               (SELECT coalesce(max(conv_id), 0) FROM outbox)))",
            [],
        )?;
        for col in ["left_at", "peer_left_at"] {
            if !has_column(&tx, "conversations", col)? {
                tx.execute_batch(&format!(
                    "ALTER TABLE conversations ADD COLUMN {col} INTEGER;"
                ))?;
            }
        }
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS left_convs (
               uuid TEXT NOT NULL,
               peer_id INTEGER NOT NULL,
               at INTEGER NOT NULL,
               PRIMARY KEY (uuid, peer_id)
             );",
        )?;
        let had_peers = tx
            .prepare("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'group_peers'")?
            .exists([])?;
        if had_peers {
            tx.execute_batch(
                "INSERT OR IGNORE INTO group_convs (group_id, conversation_id)
                   SELECT gp.group_id, c.id FROM group_peers gp JOIN conversations c ON c.peer_id = gp.peer_id;
                 DROP TABLE group_peers;",
            )?;
        }
        tx.execute_batch("PRAGMA user_version = 21;")?;
        tx.commit()?;
    }
    // 22 — 기록 삭제로 지운 글 · 받아 적용한 `Clear` 의 uuid. 같은 uuid 로 늦게 다시 온 글이 기록을 되살리거나 다시 실행되지 않고,
    // 같은 `Clear` 를 두 번 적용하지 않는다(그 사이 새 글을 지우지 않게).
    // 글 번호도 다시 쓰지 않는다 — 기록 삭제가 대화의 글을 통째로 지운 뒤 새 글이 지운 번호를 받으면 대화 작업(`wake` — 꺼낸 글 번호 집합)이
    // 새 글을 이미 꺼낸 글로 보고 실행하지 않는다(스키마 21 `conversations` 와 같은 방법).
    if v < 22 {
        let tx = conn.unchecked_transaction()?;
        let sql: String = tx.query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'messages'",
            [],
            |r| r.get(0),
        )?;
        if !sql.contains("AUTOINCREMENT") {
            let new = sql
                .replacen("CREATE TABLE \"messages\"", "CREATE TABLE messages", 1)
                .replacen("CREATE TABLE messages", "CREATE TABLE messages_new", 1)
                .replacen(
                    "id INTEGER PRIMARY KEY",
                    "id INTEGER PRIMARY KEY AUTOINCREMENT",
                    1,
                );
            if !new.contains("CREATE TABLE messages_new") || !new.contains("AUTOINCREMENT") {
                return Err(rusqlite::Error::InvalidParameterName(format!(
                    "스키마 22 — messages 정의를 알 수 없다: {sql}"
                )));
            }
            tx.execute_batch(&format!(
                "{new};
                 INSERT INTO messages_new SELECT * FROM messages;
                 DROP TABLE messages;
                 ALTER TABLE messages_new RENAME TO messages;
                 CREATE INDEX IF NOT EXISTS messages_by_conv ON messages(conversation_id);"
            ))?;
        }
        // 순번 시작 = 지금 글 · 글 번호를 가리키는 가장 큰 값(지운 글의 남은 흔적도 다시 쓰지 않는다).
        tx.execute("DELETE FROM sqlite_sequence WHERE name = 'messages'", [])?;
        tx.execute(
            "INSERT INTO sqlite_sequence (name, seq) VALUES ('messages', max(
               (SELECT coalesce(max(id), 0) FROM messages),
               (SELECT coalesce(max(message_id), 0) FROM relay_events),
               (SELECT coalesce(max(msg_id), 0) FROM outbox),
               (SELECT coalesce(max(message_id), 0) FROM cli_tx),
               (SELECT coalesce(max(read_id), 0) FROM conversations),
               (SELECT coalesce(max(activity_seen_msg), 0) FROM peers),
               (SELECT coalesce(max(sent_upto), 0) FROM shares)))",
            [],
        )?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS gone_msgs (
               uuid TEXT PRIMARY KEY,
               conversation_id INTEGER NOT NULL
             );
             PRAGMA user_version = 22;",
        )?;
        tx.commit()?;
    }
    // 23: 요청 archive 손 표시 — NULL = 자동(완료 7일 뒤) · 1 = 손으로 archive · 0 = 손으로 해제(자동 제외).
    if v < 23 {
        let tx = conn.unchecked_transaction()?;
        if !has_column(&tx, "messages", "req_archived")? {
            tx.execute_batch("ALTER TABLE messages ADD COLUMN req_archived INTEGER;")?;
        }
        tx.execute_batch("PRAGMA user_version = 23;")?;
        tx.commit()?;
    }
    // 24: 에이전트 상위 한 단계 읽기 — 0 = 폴더만(지금까지와 같다) · 1 = 바로 위 폴더도(`--add-dir`).
    if v < 24 {
        let tx = conn.unchecked_transaction()?;
        if !has_column(&tx, "agents", "parent_read")? {
            tx.execute_batch("ALTER TABLE agents ADD COLUMN parent_read INTEGER NOT NULL DEFAULT 0;")?;
        }
        tx.execute_batch("PRAGMA user_version = 24;")?;
        tx.commit()?;
    }
    // 25: 에이전트 셸 명령 실행 허용 — 0 = 읽기 전용 도구만(지금까지와 같다) · 1 = 셸 도구(`Bash` · `PowerShell`)도.
    if v < 25 {
        let tx = conn.unchecked_transaction()?;
        if !has_column(&tx, "agents", "shell")? {
            tx.execute_batch("ALTER TABLE agents ADD COLUMN shell INTEGER NOT NULL DEFAULT 0;")?;
        }
        tx.execute_batch("PRAGMA user_version = 25;")?;
        tx.commit()?;
    }
    // 26: 에이전트 아이콘 색 — 웹UI 타일 색 토큰 열쇠, 있던 에이전트는 기본(`agent-tile` — 지금까지와 같은 색).
    if v < 26 {
        let tx = conn.unchecked_transaction()?;
        if !has_column(&tx, "agents", "color")? {
            tx.execute_batch("ALTER TABLE agents ADD COLUMN color TEXT NOT NULL DEFAULT 'agent-tile';")?;
        }
        tx.execute_batch("PRAGMA user_version = 26;")?;
        tx.commit()?;
    }
    // 27: 에이전트 실행 도구(등록 뒤 고정) · Codex Git 확인 건너뜀 — 있던 에이전트는 Claude Code(지금까지와 같음).
    if v < 27 {
        let tx = conn.unchecked_transaction()?;
        if !has_column(&tx, "agents", "engine")? {
            tx.execute_batch("ALTER TABLE agents ADD COLUMN engine TEXT NOT NULL DEFAULT 'claude';")?;
        }
        if !has_column(&tx, "agents", "skip_git")? {
            tx.execute_batch("ALTER TABLE agents ADD COLUMN skip_git INTEGER NOT NULL DEFAULT 1;")?;
        }
        tx.execute_batch("PRAGMA user_version = 27;")?;
        tx.commit()?;
    }
    // 28: 대화의 마지막 에이전트 실행 명령(이 PC 가 띄운 실행 파일 + 인자 — 세부정보 '대화 정보' 복사) — 있던 대화는 없음.
    if v < 28 {
        let tx = conn.unchecked_transaction()?;
        if !has_column(&tx, "conversations", "cmd")? {
            tx.execute_batch("ALTER TABLE conversations ADD COLUMN cmd TEXT;")?;
        }
        if !has_column(&tx, "conversations", "cmd_at")? {
            tx.execute_batch("ALTER TABLE conversations ADD COLUMN cmd_at INTEGER;")?;
        }
        tx.execute_batch("PRAGMA user_version = 28;")?;
        tx.commit()?;
    }
    // 29: 상대 · 그룹 타일 색(이 PC 표시) — 있던 행은 여섯 중 무작위 한 색을 한 번 정해 저장한다(새 행은 흰색 — `peers::upsert` · `groups::add`).
    if v < 29 {
        let tx = conn.unchecked_transaction()?;
        for table in ["peers", "groups"] {
            if !has_column(&tx, table, "color")? {
                tx.execute_batch(&format!(
                    "ALTER TABLE {table} ADD COLUMN color TEXT NOT NULL DEFAULT 'agent-tile';
                     UPDATE {table} SET color = {};",
                    crate::run_opts::TILE_COLOR_RANDOM
                ))?;
            }
        }
        tx.execute_batch("PRAGMA user_version = 29;")?;
        tx.commit()?;
    }
    // 30: 5초 새로 고침 경로의 색인 — 글마다 보내기 줄 찾기(`outbox::for_message`), 대화 안 순서(`lc` · `uuid`) 끝 글.
    if v < 30 {
        conn.execute_batch(
            "BEGIN;
             CREATE INDEX IF NOT EXISTS outbox_msg ON outbox (msg_id);
             CREATE INDEX IF NOT EXISTS messages_conv_lc ON messages (conversation_id, lc, uuid);
             PRAGMA user_version = 30;
             COMMIT;",
        )?;
    }
    // 31: 에이전트 아이콘 — 있던 에이전트는 id 순으로 가장 적게 쓰인 것 가운데 무작위(세트 크기까지 겹치지 않음)를 한 번 정해 저장한다.
    if v < 31 {
        let tx = conn.unchecked_transaction()?;
        if !has_column(&tx, "agents", "icon")? {
            tx.execute_batch("ALTER TABLE agents ADD COLUMN icon TEXT NOT NULL DEFAULT '';")?;
        }
        let ids: Vec<i64> = tx
            .prepare("SELECT id FROM agents WHERE icon = '' ORDER BY id")?
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        for id in ids {
            let icon = crate::agents::pick_icon(&tx)?;
            tx.execute("UPDATE agents SET icon = ?2 WHERE id = ?1", rusqlite::params![id, icon])?;
        }
        tx.execute_batch("PRAGMA user_version = 31;")?;
        tx.commit()?;
    }
    // 32: 내장 아이콘 세트 교체 — 세트 밖 에이전트 아이콘(옛 동물 · 빈 값)은 id 순으로 새 세트에서, 세트 밖 타일 내장 그림(`set:` — 옛 장비 그림)은
    // 나 → 상대(id 순) → 그룹(id 순) 차례로 사람 캐릭터에서 다시 정한다(둘 다 가장 적게 쓰인 것 가운데 무작위). 올린 그림 · 그림 없음은 그대로.
    if v < 32 {
        let tx = conn.unchecked_transaction()?;
        let ids: Vec<(i64, String)> = tx
            .prepare("SELECT id, icon FROM agents ORDER BY id")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        for (id, icon) in ids {
            if !crate::agents::ICONS.contains(&icon.as_str()) {
                let icon = crate::agents::pick_icon(&tx)?;
                tx.execute("UPDATE agents SET icon = ?2 WHERE id = ?1", rusqlite::params![id, icon])?;
            }
        }
        let stale = |icon: &str| {
            icon.strip_prefix(crate::run_opts::TILE_ICON_PREFIX)
                .is_some_and(|k| !crate::run_opts::TILE_ICONS.contains(&k))
        };
        if crate::settings::get(&tx, crate::run_opts::ME_ICON_KEY)?.is_some_and(|i| stale(&i)) {
            let icon = crate::run_opts::pick_tile_icon(&tx)?;
            crate::settings::set(&tx, crate::run_opts::ME_ICON_KEY, &icon)?;
        }
        for table in ["peers", "groups"] {
            let rows: Vec<(i64, String)> = tx
                .prepare(&format!("SELECT id, icon FROM {table} WHERE icon IS NOT NULL ORDER BY id"))?
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?;
            for (id, icon) in rows {
                if stale(&icon) {
                    let icon = crate::run_opts::pick_tile_icon(&tx)?;
                    tx.execute(&format!("UPDATE {table} SET icon = ?2 WHERE id = ?1"), rusqlite::params![id, icon])?;
                }
            }
        }
        tx.execute_batch("PRAGMA user_version = 32;")?;
        tx.commit()?;
    }
    // 33: 에이전트 폴더 보기 허용 — 있던 에이전트는 끔.
    if v < 33 {
        let tx = conn.unchecked_transaction()?;
        if !has_column(&tx, "agents", "browse")? {
            tx.execute_batch("ALTER TABLE agents ADD COLUMN browse INTEGER NOT NULL DEFAULT 0;")?;
        }
        tx.execute_batch("PRAGMA user_version = 33;")?;
        tx.commit()?;
    }
    // 34: 레일 폴더 — 상대 · 그룹 타일 보기 묶음(이 PC 에만). 한 타일 한 폴더 = 소속 표의 키.
    if v < 34 {
        conn.execute_batch(
            "BEGIN;
             CREATE TABLE IF NOT EXISTS rail_folders (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 name TEXT NOT NULL UNIQUE,
                 pos INTEGER NOT NULL DEFAULT 0,
                 open INTEGER NOT NULL DEFAULT 1
             );
             CREATE TABLE IF NOT EXISTS rail_folder_items (
                 kind TEXT NOT NULL,
                 item_id INTEGER NOT NULL,
                 folder_id INTEGER NOT NULL,
                 PRIMARY KEY (kind, item_id)
             );
             PRAGMA user_version = 34;
             COMMIT;",
        )?;
    }
    // 35: 필터(레일 폴더) 아이콘 색 · 대화 이름 글자색(둘 다 이 PC 에만). 있던 필터는 흰색(전에는 색이 없었다), 대화는 기본(NULL).
    if v < 35 {
        let tx = conn.unchecked_transaction()?;
        for (table, col, ty) in [
            ("rail_folders", "color", "TEXT NOT NULL DEFAULT 'white'"),
            ("conversations", "title_color", "TEXT"),
        ] {
            if !has_column(&tx, table, col)? {
                tx.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {col} {ty};"))?;
            }
        }
        tx.execute_batch("PRAGMA user_version = 35;")?;
        tx.commit()?;
    }
    // 36: 대화 메모(이 PC 에만 — 상대 · 관람자에 보내지 않는 사용자 기록). NULL = 없음.
    if v < 36 {
        let tx = conn.unchecked_transaction()?;
        if !has_column(&tx, "conversations", "memo")? {
            tx.execute_batch("ALTER TABLE conversations ADD COLUMN memo TEXT;")?;
        }
        tx.execute_batch("PRAGMA user_version = 36;")?;
        tx.commit()?;
    }
    Ok(conn)
}

/// [`vacuum_if_sparse`] 가 VACUUM 하는 빈 바이트 하한(작은 DB 는 하지 않는다).
pub const VACUUM_MIN_FREE: i64 = 4 * 1024 * 1024;

/// 빈 페이지가 [`VACUUM_MIN_FREE`] 이상이고 전체의 1/4 이상이면 `VACUUM` 하고 참(지운 만큼 파일을 줄인다). 시작 때 한 번.
pub fn vacuum_if_sparse(conn: &Connection) -> rusqlite::Result<bool> {
    let pragma = |name: &str| conn.query_row(&format!("PRAGMA {name}"), [], |r| r.get::<_, i64>(0));
    let (pages, free, size) = (pragma("page_count")?, pragma("freelist_count")?, pragma("page_size")?);
    if free * size < VACUUM_MIN_FREE || free * 4 < pages {
        return Ok(false);
    }
    conn.execute_batch("VACUUM")?;
    Ok(true)
}

/// 방향으로 정한 "이 PC 의 글" — 보낸 대화(`out`)의 사람 글 · 받은 대화(`in`)의 에이전트 답 · 공유 사본(`shared`)은 없음. `messages` 행
/// 문맥의 SQL 식.
pub const MINE_BY_DIR: &str =
    "(CASE (SELECT dir FROM conversations c WHERE c.id = messages.conversation_id)
    WHEN 'out' THEN author = 'human' WHEN 'shared' THEN 0 ELSE author = 'agent' END)";

/// `{db}.v{버전}.bak` — 스키마를 올리기 전 사본.
pub fn backup_path(path: &Path, version: i64) -> std::path::PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".v{version}.bak"));
    path.with_file_name(name)
}

/// `VACUUM INTO` 는 열린 연결에서도 일관된 사본을 만든다. 임시 이름에 뜬 뒤 바꿔 — 뜨다 끊긴 반쪽 파일이 사본 이름으로 남지 않는다
/// (남은 임시 파일은 지우고 다시 뜬다).
fn backup_before_migration(conn: &Connection, path: &Path, version: i64) -> rusqlite::Result<()> {
    let to = backup_path(path, version);
    if to.exists() {
        return Ok(());
    }
    let mut tmp = to.clone().into_os_string();
    tmp.push(".tmp");
    let tmp = std::path::PathBuf::from(tmp);
    let io = |e: std::io::Error| rusqlite::Error::ToSqlConversionFailure(Box::new(e));
    match std::fs::remove_file(&tmp) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(io(e)),
        _ => {}
    }
    conn.execute("VACUUM INTO ?1", [tmp.to_string_lossy()])?;
    std::fs::rename(&tmp, &to).map_err(io)
}

fn has_column(conn: &Connection, table: &str, col: &str) -> rusqlite::Result<bool> {
    conn.prepare(&format!(
        "SELECT 1 FROM pragma_table_info('{table}') WHERE name = ?1"
    ))?
    .exists([col])
}

pub fn user_version(conn: &Connection) -> rusqlite::Result<i64> {
    conn.query_row("PRAGMA user_version", [], |r| r.get(0))
}
