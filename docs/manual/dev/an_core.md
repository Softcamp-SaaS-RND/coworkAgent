# an_core

## 개요

`an-core`(`crates/core`) — base Layer. 데이터 경로 · SQLite 열기 · 파일 로그 회전 · 단일 인스턴스 잠금 · 핸드오프 정보 · 보내기 보관(outbox) ·
CLI 트랜잭션 표.
OS UI · HTTP · 암호를 모른다(SPKI 는 BLOB 으로만).

`chat` 은 도메인별 하위 모듈(`crates/core/src/chat/`)로 나뉜다 — 공개 경로는 `an_core::chat::X` 그대로(`mod.rs` 의 `pub use`).

| 하위 모듈 | 담는 것 |
| --- | --- |
| `chat/mod.rs` | 대화 · 글 타입 · 행 읽기 · 공통 SQL |
| `chat/conversation.rs` | 대화 열기 · 찾기 · 목록 · 제목 · 별 · 읽음 · 나가기 · 지우기 · 비우기 · 요약 · 정보 |
| `chat/message.rs` | 글 쓰기 · 읽기 · 상태 · 고치기 · 북마크 · 페이지 |
| `chat/request.rs` | 요청 상태 · 메모 · 보관 · 개수 |
| `chat/activity.rs` | 내 활동 |
| `chat/search.rs` | 검색 |
| `chat/relay.rs` | 자동 왕복 표시 |
| `chat/session.rs` | 에이전트 세션 · 컨텍스트 · 실행 명령 · 실행 표시 |

## 공개 계약

- `paths::Paths` — `legacy_root()` · `adopt_legacy(legacy)`(개명 전 이름 `LEGACY_APP_DIR` 의 데이터를 첫 실행 때 이어받음 — 옛 `instance.lock` 을 잡고 항목별로 옮김 · 옛 DB · 로그는 새 이름, 옛 앱 실행 중 · 같은 데이터(신원 · DB)가 두 루트 모두에 있으면 오류로 시작 멈춤, 반쯤 옮긴 상태는 이어서 옮김 · 옛 DB 곁 파일(`-journal` · `-wal` · `-shm`)도 새 DB 이름으로 — 곁 파일만 남아도 옮김, 다시 불러도 안전) · `default_root()`(Windows `%LOCALAPPDATA%\coworkAgent` · macOS `~/Library/Application Support/coworkAgent`) ·
  `under(root)` · `db_file` · `log_dir` · `log_file` · `lock_file` · `instance_file` · `identity_file` · `ensure()` · `restrict()`(#1a — 루트를 소유자
  전용으로, 주 인스턴스가 잠금 뒤 매 시작) · `instance_pid_file` · `supervisor_lock_file` · `supervisor_pid_file`(#1n) · `update_skip_file`(#1y — `update-skip.txt`, 되돌렸거나 확인에 떨어진 태그) · `update_note_file`(#1y — `update.txt`, 감시가 남긴 자동 업데이트 결과). 경로 API 는 루트를 인자로 받는다 —
  환경 변수 스위치는 디버그 빌드의 `DATA_DIR_ENV`(`COWORKAGENT_DATA_DIR` — `default_root` 를 바꾸고 `legacy_root` 는 없음, 시험 전용) 하나뿐. `paths::protected_roots()` ·
  `agent_folder_problem(folder) -> Option<이유>`(데이터 루트를 품음 · 그 안 · 네트워크 경로 — 등록 · 수정 · 실행 직전) · `folder_blocked(folder, roots)` ·
  `parent_read_dir(folder) -> Option<PathBuf>`(#05-2 — 상위 한 단계 읽기로 `--add-dir` 에 줄 바로 위 폴더. 위가 없음 · 드라이브 루트 · 사용자 홈 ·
  `agent_folder_problem` 이면 `None`, 비교는 정규화 · 대소문자 무시, 돌려주는 값은 정규화 전 경로).
- `owner_only::restrict(dir)`(#1a) — Windows 보호 DACL(토큰 사용자 SID · SYSTEM, `FILE_ALL_ACCESS`, 하위 상속) · Unix 0700.
- `sync::lock(&Mutex<T>)`(#1a) — 오염된 잠금도 안의 값을 꺼내 계속 쓴다(warn). 원시 `.lock().expect(` 는 쓰지 않는다.
- `db::open(path)` — 스키마를 `SCHEMA_VERSION`(30)으로 올린다(→ 2 `peers` 표, → 3 `settings` 표, → 4 `agents` · `conversations` · `messages` 표, → 5
  `messages` 에 `reply_to` · `turns` · `duration_ms` — 한 트랜잭션, 있는 열은 건너뜀). 더 새 스키마면 오류. 올리기 전 `{db}.v{버전}.bak`
  사본(`db::backup_path`, `VACUUM INTO` 를 `….bak.tmp` 에 뜬 뒤 이름 바꿈 — 끊긴 반쪽 파일을 사본으로 믿지 않는다, 남은 `.tmp` 는 지우고 다시) — 이전 실행 파일로 롤백할 때 DB 를 이 사본으로 바꿔 쓴다. → 6 `messages` 에 `mine` ·
  `exec` · `lc`(이전 이력은 방향 · id 로 채움). → 7 `conversations` 에 `relay_agent` · `relay_cap` · `relay_count` · `relay_on` ·
  `relay_blocked`(자동 왕복 D24). → 8 `messages` 에 `via`(글의 출처 — `cli` · NULL). → 9 `peers` 에 `grp` · `model` · `effort`, `agents` 에 `grp`. → 10 `conversations` 에
  `title`, `peers` 에 `alias` · `icon`(이 PC 에만 — 상대에 보내지 않는다). → 11 `conversations` 에 `starred_at` · `read_id`, `messages` 에 `saved_at` ·
  `model` · `effort`, `peers` 에 `activity_seen_msg` · `activity_seen_event`(내 활동을 본 마지막 글 · 기록 id), `relay_events` 표(자동 왕복 시작 ·
  끝 + 내 글이 실패로 바뀐 순간 `failed` · `message_id`), 색인 `messages_by_conv` · `relay_events_by_conv` · `relay_events_by_message`(이전 대화는 다
  읽은 것 · 이전 활동은 본 것으로 채움). → 12 `messages` 에 `request` · `done_at` · `agent` · `refused`, `peers` 에 `seen_at` · `focus`,
  `agent_sessions` 표(대화 × 에이전트 세션 — 멘션). → 13 `outbox` 표(보내기 보관) · 색인 `outbox_peer` · `cli_tx` 표(CLI 트랜잭션 — #1c,
  `CREATE TABLE IF NOT EXISTS` 묶음). → 14 `messages` 에 `req_state` · `req_note` · `req_at`(#1d — 요청 글은 `done_at` 이 있으면 `done`, 없으면
  `wait`), 목록 밖 `settings.claude_model` 삭제 · `peers.model` → `NULL`, 못 보낸 옛 완료 알림(outbox `kind = 'done'`)은 같은 자리 · 순서로 `ReqState` 프레임(완료 → `done` ·
  취소 → `wait`)으로 바꾸고 그 요청 글에 잇는다(`done_at` 열은 남기되 읽지 않는다). → 15 `messages.edited_at`(#1f — 편집 시각, 한 트랜잭션).
  `busy_timeout` 5초(여러 연결이 같은 파일).
  `db::user_version(conn)` · `db::write_tx(conn)`(쓰기 트랜잭션 `BEGIN IMMEDIATE` — 읽고 쓰는 지연 트랜잭션이 다른 연결의 쓰기와 겹쳐 기다리지 않고
  `database is locked` 로 실패하지 않게, 앱의 쓰기 트랜잭션은 모두 이것).
  `db::vacuum_if_sparse(conn) -> rusqlite::Result<bool>`(#1y — `page_count` · `freelist_count` · `page_size` 로 빈 바이트 ≥ `VACUUM_MIN_FREE`(4 MiB) 이고 빈 페이지 × 4 ≥
  전체이면 `VACUUM` · 참, 앱 시작 때 한 번).
  `db::Connection` · `db::Error` 재노출. `db::db_err(e: db::Error) -> io::Error`(#1p — `io::Error::other`, agent · app · net 이 `map_err(db_err)` 로
  함께 쓴다. `Error` 는 `rusqlite::Error` 라 `From` 을 구현할 수 없다).
- `peers` — `Peer { id, spki, name, host, addr, my_ok, their_ok, round, group, model, effort, alias, icon, seen_at, focus }` · `paired()` ·
  `online(now)`(마지막 통신 `seen_at` 이 `ONLINE_WITHIN` 75초 안 — 받은 시각이 지금보다 뒤면 오프라인) · `set_presence(id, focus)`(시각 = 지금 +
  집중 — `Pong` · 집중 거절 둘 다) · `touch(conn, spki)`(#1c — 통신 성공: 그 키의 `seen_at` = 지금, 집중은 그대로, 없는 키면 아무 일도 없음. 10초
  안에 이미 적었으면 쓰지 않는다 — 읽기로 먼저 걸러 다른 연결의 쓰기를 막지 않게) · `set_addr(id, addr)`. `upsert(…, round)`(있으면 승인 초기화) ·
  `by_spki` · `by_id` · `list` · `count_unapproved` · `set_my_ok` · `set_their_ok(spki, round)`(같은 세대 · 실제 전이만 true) ·
  `remove` · `remove_spki` · `set_meta(id, group, model, effort)`(`group` = 옛 자유 입력 이름표 — #1j 화면은 쓰지 않는다) · `set_tile(id, alias, icon)`(통째로 바꿈, `None` = 지움 — 이 PC 만의 표시 ·
  실행 설정).
- `settings::get(conn, key)` · `set(conn, key, value)` — 문자열 설정. `FOCUS_KEY`(`focus`) · `focus(conn)`(값 `1` 만 켜짐 — 읽기 오류는 그대로). `AUTOSTART_KEY`(`autostart`) ·
  `autostart(conn)`(없으면 켜짐 — D13, 값 `0` 만 꺼짐, #1e).
- `agents::READ_ONLY_TOOLS`(`Read` · `Grep` · `Glob`, D31 — #05-3 에서 `LS` · `NotebookRead` 뺌: claude 2.1.308 에 없는 도구, `an-agent` `tests/tools_canary.rs` 가 실제 도구 목록과 대조) — 모든 실행의 도구(#1d — 프로필마다 고르지 않는다).
- `agents::Agent.parent_read`(#05-2 — 상위 한 단계 읽기 허용) · `Agent.shell`(#05-3 — 셸 명령 실행 허용) · `add_with(conn, name, folder, prompt, parent_read, shell)`(`add` = 둘 다 끔) ·
  `update(conn, id, folder, prompt, group, parent_read, shell)` — 폴더 · `parent_read` · `shell` 이 바뀌면 새 세대(`uid`) · `forget_sessions`(끈 뒤 위 폴더 내용 · 셸 출력이 든 세션 · 요약을 잇지 않게).
  `agents::SHELL_TOOLS` — 셸을 켠 실행에 더하는 도구(Windows `Bash` · `PowerShell`, 그 밖 `Bash`).
  `agents::ICON_COLORS`(#1z-7 — `agent-tile` · `peer-1` ~ `peer-5` · 끝 `white`(투명 바탕 — #1z-26 부터 새 에이전트 · 상대 · 그룹 · 필터의 처음 색, 스키마 29 옮기기 무작위 색 `run_opts::TILE_COLOR_RANDOM` 은 앞 여섯), 웹UI 타일 색 클래스 이름, 첫 값 기본) · `Agent.color` · `set_color(conn, id, color)` — 색만 바꾼다(세대 · 세션 그대로,
  값 검사는 부르는 쪽). 이 PC 화면에만 — 상대 PC 에 보내는 에이전트 목록(`names`)에 없다.
  `agents::ICONS`(AI 캐릭터 16 열쇠 `ai_01` ~ `ai_16` — AI 생성 128px, 그림은 `crates/app/web/agent-icons/{열쇠}.png`, 출처 `NOTICE.txt`) · `Agent.icon` · `set_icon(conn, id, icon)`(아이콘만 — 세대 · 세션 그대로,
  값 검사는 부르는 쪽) · `pick_icon(conn)`(지금 가장 적게 쓰인 열쇠들 가운데 무작위 — `add_with` 가 새 에이전트에 쓴다) · `clean_remote_icons(names, icons)`(상대가 보낸 열쇠 거르기 —
  길이가 다르면 전부 빈 문자열, 세트 밖은 그 칸 빈 문자열). 아이콘 열쇠는 상대 PC 에 보낸다(`Response::Agents.icons`), 색은 보내지 않는다.
- `agents` — `Agent { id, name, folder, prompt, group, uid }`(`uid` = 세대 — 등록 · 폴더 변경 때 새 값) · `add(conn, name, folder, prompt)`(`agents.tools`
  열은 `NOT NULL` 이라 5개를 적어 두고 읽지 않는다) · `by_name` ·
  `by_id` · `list` · `remove` · `update(id, folder, prompt, group)`(`group` 은 #1j 화면이 쓰지 않는다 · 이름은 바꾸지 않는다 — 대화 · 상대 PC 가 이름으로 부른다. 폴더가 바뀌면
  그 에이전트가 이어 가던 세션(받은 대화 · 내가 연 자동 왕복 · 멘션 `agent_sessions`)을 비운다 — `forget_sessions(name)`, `remove` 도 같다 — Claude 세션은 폴더에 묶여 있다).
- `chat` — `Dir{Out,In,Shared}`(#1o `shared` = 남이 나를 관람자로 넣은 사본) · `Message.owner` · `find_own` · `Author{Human,Agent}` · `State{Sent,Queued,Running,Done,Error,Undelivered}` · `Conversation` · `Message`.
  `open_conversation(uuid, peer_id, agent, dir)`(다른 상대의 같은 uuid 는 오류) · `open_refused(&err)`(그 오류가 거절 — 다른 상대 uuid · 묘비 — 인가, 잠금 등은 아님) · `peer_pending_runs(peer_id)`(그 상대와의 대화에서 상대가 보낸 실행 대상 — `mine` 아님 · exec — 의 대기 + 실행 수) · `find(uuid, peer_id)` · `by_id` · `list` · `set_session` ·
  `add_message` · `add_reply(…, reply_to, turns, duration_ms)`(에이전트 답) · `set_state` · `messages` · `message_by_uuid` ·
  `pending(conv)`(DB 대기열 — 커서 없이 매번 처음부터) · `pending_conversations` · `summaries`(`Summary{conversation, title(이 PC 에서 붙인 제목,
  없으면 첫 사람 메시지 앞 40자), last_state, last_at}`, 최근 것 먼저) · `Summary.last: Option<LastMessage{text, author, mine, agent, via}>`(#1j — 대화
  목록 미리보기: 마지막 글 본문 앞 `PREVIEW_CHARS`(120)자 · 쓴 쪽 · 이 PC 쪽 글인가 · 멘션 에이전트 · 출처(`cli`), 글이 없으면 `None` — 마지막 = 화면과 같은 `(lc, uuid)` 순서, `last_state` · `last_at` 도 그 글) · `set_title(id, title)`(`None` = 지움) ·
  `messages_tail(conn, id, n)`(#1z-4 개요 미리보기 — `messages` 와 같은 `(lc, uuid)` 순서의 끝 n 개, SQL `LIMIT`, 오래된 것부터) ·
  `messages_across(mine, scope, author, request, q, limit)`(대화를 가로지른 글 — 범위 `Scope::All` · `Peer(id)` · `Group(id)`(#1i — 넣은 대화
  `group_convs`, #1w 그룹 = 대화만) · 종류 · 사람 글
  종류(`request` — 사람 글만) · 본문 일치를 거른 뒤 최신 `limit` 건) · `saved(scope, conversation, limit)` · `Summary.pos`(손으로 놓은 자리 — 목록 자체는 최근
  활동순 그대로). 새 대화(세션 생성 포함) `pos = min - 1`(맨 위). `Message` 에 `created_at` · `reply_to` · `turns` · `duration_ms` · `mine`(이 PC 의 글) · `exec`(실행 요청) ·
  `lc`(양쪽 공통 순서 — 램포트 시계, `messages` 는 `(lc, uuid)` 순) · `via`(`Some("cli")` = 사용자 AI 에이전트가 CLI 로 쓴 글, 동작은 사람 글과 같다). `set_via(id, via)`(`VIA_CLI` 만 남기고 그 밖 값은 NULL — 삽입과 같은 트랜잭션에서 부른다). `add_human(…, mine, exec)` · `observe(id, lc)`(받은 글의 순서 — 1 ~ `MAX_LC` 만, 밖이면 무시) ·
  `last_exec_before(conv, &msg)` · `notes_between(conv, after, &before)`(실행 맥락) · 대기열은 실행 요청만(작성자 무관 — 에이전트발 포함).
  작업 화면(이 PC 에만): `set_starred(id, on)` · `set_title_color(id, color | None)`(#1z-26 — 대화 이름 글자색, 값 검사 `run_opts::clean_title_color`) · `marks(id) -> Marks`(제목 · ★ · 글자색) ·
  `forget_peer_convs(peer_id)`(#1z-26 — 페어링 해제 상대(상대 행 없음)의 대화마다 `delete_conversation` 뒤 그 id 앞 남은 `outbox` · `left_convs` 도 지움 → 지운 대화 수, 상대 행 확인은 부르는 쪽) · `mark_read(id, upto)`(화면이 받은 마지막 글까지 — 뒤로 가지 않음, 그 대화
  글이 아니면 거짓) · `set_saved(msg, on)` · `saved(peer?, conversation?, limit)`(저장 순) · `add_relay_event(conv, RelayMark, detail)` ·
  `activity(peer?, ActivityFilter, q?, limit)`(상대 쪽 글 · 실패한 내 글 · 자동 왕복 기록, 최신순) · `activity_unseen(peer?)` · `activity_upto()` ·
  `mark_activity_seen(peer?, (message, event))`(받은 범위까지 — 뒤로 가지 않고 지금 마지막 항목을 넘지 않음) · `search(q, limit, closed)`(#1z-8 — `closed` 거짓이면 닫힌 대화(`closed_sql` = 웹UI `convClosed` 와 같은 규칙: 내가 나감 · 상대가 나감 · 끝난 공유 사본)의 글 · 제목을 뺀다; 메시지 · 대화 ·
  사람 · 에이전트 묶음) · `set_run(id, turns, duration_ms, model, effort)`. `set_state` · `set_flags` 는 내 글이 `error` 로 바뀌는 순간을 `relay_events`
  `failed` 로 남긴다 — 본 뒤 실패로 바뀐 글도 다시 안 본 것으로 센다(글 id 는 그대로라). `Summary` 에 `starred` · `unread`, `Message` 에 `saved_at` · `model` · `effort`.
  자동 왕복: `Conversation.relay: Option<Relay{agent, cap, count, on}>` · `relay_blocked`, `set_relay(id, agent, cap)` ·
  `relay_on(id, on, reset)` · `relay_step(id) -> count` · `set_blocked(id, bool)` · `add_agent_request`(에이전트발 실행 요청) ·
  `set_flags(id, mine, exec, state)` · `mark_relayed(id, agent)`(받은 쪽: 자동 왕복 대화 · 상대 에이전트 이름 — `relay` 의 cap · on 은 없음).
  #18: `Message` 에 `request`(요청 — 아니면 질의) · `agent`(멘션 — 부른 · 실행한 에이전트) · `refused`(보낸 쪽 — 상대 거절 코드).
  `set_request(id, bool)`(요청이면 `req_state = wait`, 질의면 `NULL`) · `set_agent(id, Option)` · `set_refused(id, Option)`(다시
  보내면 `None`) · `message_by_id` · `agent_session(conv, agent)` · `set_agent_session(conv, agent, session)`.
  #1d: `ReqState`(`Wait` · `Accepted` · `Rejected` · `Done` — `as_str` · `parse` · `can_become`(지금 상태 말고 어디로든 — 되돌리기 포함)) ·
  `Message.req_state` · `req_note` · `req_at` · `set_req_state(id, state, note)`(옮김 검사는 부르는 쪽) · `MAX_REQ_NOTE`(200) ·
  `clean_req_note`(#1z — 여러 줄: CRLF → LF, 줄바꿈 말고 제어 문자 없음, 오류 "의견은 200자까지, 제어 문자 없이") · `note_to_wire` · `note_from_wire`(상대에게 보내는 꼴 = 줄바꿈 → U+2028 — Cc 가 아니라 이전 버전 `clean_label` 통과, 받는 쪽이 되돌림 — `an-agent` `set_req_state` · `inbound_req_state`) · `AskFilter`(`Query` · `Request(Option<ReqState>, bool)` — `messages_across` 의 종류 · 상태 거르기, 둘째 = archive 만(#1y — 거짓 = archive 제외)).
  #1f: `Message.edited_at` · `edit_text(id, text)`(본문 · 편집 시각만 — uuid · `lc` · 요청 상태 · 저장 그대로) · `delete_message(id)`(글 + 그 글의
  `cli_tx` · `relay_events` · 실패 보관 outbox 행, 답은 남는다 · 읽음 · 내 활동 본 표시를 남은 최대 id 로 낮춤 — 지운 id 를 다음 글이 다시 받아도
  안 읽음으로 보이게, 부르는 쪽이 트랜잭션) · `RelayMark::SyncFailed(Option<글 id>)`(`sync_failed` — 편집 실패는
  그 글에 이어 글을 지우면 기록도 지워진다) ·
  `ActivityKind::SyncFailed`(내 활동 — 전체 · 실패 거르기에 들고 안 본 수에 든다, 자동 왕복 거르기에는 없다).
- `outbox`(#1c — D7 보내기 보관) — 상대에게 가는 대화 프레임 1개 = 행 1개(프레임 내용은 모른다 — 직렬화된 JSON 그대로). `Item{id, peer_id, conv_id,
  msg_id, kind, frame, key, state, tries, waited, next_at, last_error, due_in}`(`state` = `pending` · `inflight` · `failed`, `due_in` = 다음 시각까지
  남은 초). `add(conn, peer, conv?, msg?, kind, frame, key?, state)`(`key` 가 같은 `pending` 행이 그 상대에 있으면 그 행의 프레임만 바꿈 — 마지막
  값만) · `head(peer)`(줄 맨 앞 — `pending` · `inflight` 중 가장 오래된 것) · `has_before(conv, id, except)`(같은 대화에 앞선 행 — `except` 종류는
  세지 않음) · `failing(peer)`(시도 1번 이상인 `pending` 이 있나 — 닿지 않고 있음) · `get` · `set_state` · `retry(id, delay, cap, error) -> 기다린
  합`(줄로 되돌림 · `tries` +1 · 지난 시도부터 실제로 흐른 시간을 `cap` 까지만 `waited` 에 더함 · 보내는 동안 `hurry` 를 받았으면 지금 다시) ·
  `queued_for(peer)`(기다리는 `pending` 행 — 포기 대상, 보내는 중은 빼고) · `prune_failed(days)` · `hurry(peer)`(지금 보내게 — `inflight` 는 표시만) · `fail(id, error)` · `remove` · `pending_peers()`(남은
  `inflight` 를 `pending` 으로 되돌리고 보낼 것이 남은 상대) · `for_message(msg)`(그 글을 실어 나르는 최근 행 — 화면 표시 · 편집 가능 판정, 반영 행 `EDIT`(`msg_edit`) · `DELETE`(`msg_delete`)는 뺀다 — #1f) · `clear_failed(msg)`.
- `cli_tx`(#1c — CLI 트랜잭션) — `Tx{id, key, message_id, created_at, asked_at, unreachable_since, stalled_at}`. `key_ok(key)`(1 ~ 64자
  `[A-Za-z0-9._-]`) · `create(key?, message_id)`(키 UNIQUE — 같은 키 두 번은 오류) · `by_id` · `by_key` · `by_message(message_id)` · `due(id, every)`(아직 묻지 않았거나 마지막
  질의가 `every` 초 전) · `asked(id)` · `reached(id)`(닿지 않음 시작을 지움 — 멈춘 뒤면 그대로) · `unreachable(id, stall_after) -> 멈췄나`(처음이면
  시작 시각, `stall_after` 초 지나면 `stalled_at`) · `resume(id)`(멈춤 · 닿지 않음 · 질의 시각을 지우고 다시 판정 — `wait`).
- `run_opts` — 실행 옵션 · 화면 설정의 검증과 기본값 단일 지점. `DEFAULT_MODEL`(`sonnet`) · `DEFAULT_EFFORT`(`high`) · `EFFORTS` ·
  설정 키 `MODEL_KEY` · `EFFORT_KEY` · `THEME_KEY`(`ui_theme` — `THEMES` `light` · `dark` · `paper` · `slate` · `sage`, 없거나 틀리면 `THEMES[0]` = `light` — #1x · #1z-28) · `TILE_SIZE_KEY`(`ui_tile_size`
  — `TILE_SIZES` `small` · `normal`, #1x) · `HOME_VIEW_KEY`(`ui_home_view` — `HOME_VIEWS` `preview` · `list`, #1z-4) · `HOME_ZOOM_KEY`(`ui_home_zoom` — `HOME_ZOOMS` 100 · 125 · 150 · 175 · 200, `home_zoom` 없거나 밖이면 100, #1z-6) · `SIDE_WIDTH_KEY` · `RAIL_WIDTH_KEY`(`ui_rail_width` — `RAIL_WIDTHS` 64 ~ 360, `rail_width` 없거나 밖이면 `None`, #1z-26) · `ME_ALIAS_KEY` · `ME_ICON_KEY` · `MODELS`(`opus` · `sonnet` · `haiku` — #1d) · `valid_model`(목록 안) ·
  `valid_effort` · `clean_group` · `clean_alias` · `clean_title` · `clean_title_color`(#1z-26 — `""` = 기본 `None`, 아이콘 색 앞 여섯만 — 흰색 아님) · `clean_icon`(PNG data URL 또는 내장 그림 `set:{열쇠}` — `TILE_ICON_PREFIX` · `TILE_ICONS` 사람 캐릭터 16 `user_01` ~ `user_16`, 그림은 `crates/app/web/tile-icons/{열쇠}.png` · `pick_tile_icon` — 나 · 상대 · 그룹을 함께 세어 가장 적게 쓰인 것 가운데 무작위) · `defaults` · `resolve(conn, peer)`(상대 덮어쓰기 →
  전역 → 기본값) · `theme` · `tile_size`(없거나 틀리면 `small`) · `home_view`(없거나 틀리면 `preview`) · `side_width` · `me_tile`. 읽기는 `rusqlite::Result` — 없거나 틀린 값만 기본값, DB 오류는 그대로 낸다.
- `log_file::FileLogger::install(path, level)` — `LOG_ROTATE_BYTES`(1 MiB)를 넘게 되는 기록 전에 `.1` 로 회전(1개 보관). 패닉 훅도 단다(#1e) —
  `error` "패닉: {메시지} — {파일}:{줄}" 뒤 기본 훅(stderr).
- `groups`(#1i — 이 PC 에만): `Group{id, name, icon, pos, convs}`(`convs` = 넣은 대화 — #1w 그룹 = 대화만, 상대 소속 API 없음) ·
  `clean_name`(1 ~ `NAME_CHARS` 40자) · `fit_name(raw)`(#1j — 옛 자유 입력 그룹 이름 → 그룹 이름: 제어 문자 빼고 앞뒤 공백 지운 앞 40자, 빈 값 `None`) ·
  `list`(자리 순) · `by_id` · `name_taken(name,
  except)` · `add`(끝에) · `rename` · `set_icon` · `remove`(소속 `group_convs` 함께 — 외래 키를 켜지 않는 DB) · `unknown_conversations` · `change(id, add, remove)` ·
  `join(id, conv)`(부르는 쪽 트랜잭션 안 — 새 대화) · `reorder(Order::{Peers, Groups, Conversations}, ids)`(겹침 · 없는 id → `Err(문구)`, 빠진 id 는 제 자리).
  스키마 16: `peers.pos`(새 상대 `max + 1`, `peers::list` = `ORDER BY pos, id`) · `conversations.pos` · `groups`(AUTOINCREMENT) · `group_convs`.
  스키마 17(#1h): `peers.id` AUTOINCREMENT — 지금 정의(뒤에 붙인 열 포함)로 새 표 · 번호째 복사 · 옛 표 지움 · 이름 바꿈(정의 머리 `CREATE TABLE peers` ·
  `CREATE TABLE "peers"` 둘 다, 그 밖이면 오류), 순번 = `max(peers.id, conversations.peer_id, outbox.peer_id)` — 지운 상대의 번호를 다시 쓰지 않는다.
  있는 상대의 `upsert`(충돌 → 갱신)도 순번을 하나 쓴다(빈 번호만 생김).
  스키마 18(#1j, 한 트랜잭션): `group_peers(group_id, peer_id)` PRIMARY KEY · 색인 `group_peers_peer` · 옛 `peers.grp` 값(`ORDER BY pos, id`)을 `fit_name` 한
  같은 이름 그룹(없으면 `add`)에 넣는다 — 빈 이름은 건너뜀. `agents.grp` 는 읽지 않는다(열은 그대로).
  스키마 19(#1m, 한 트랜잭션): `messages.ctx_tokens` · `ctx_op` · `ctx_seeds(conversation_id, agent, text)`. `chat::Author::Context` · `set_ctx_tokens` ·
  `add_context` · `finish_context` · `sessions(conv)` · `clear_sessions(conv, keep_seeds)` · `set_ctx_seed` · `ctx_seed` · `drop_ctx_seed`, `pending` 은 구분선
  글 먼저 · 구분선은 내 활동 · 미리보기 · 안 읽음 · 가로지른 글 · 메모 범위에서 뺌.
  스키마 35(#1z-26, 한 트랜잭션): `rail_folders.color`(TEXT NOT NULL DEFAULT 'white' — 있던 필터도 흰색) · `conversations.title_color`(TEXT — NULL = 기본, 이 PC 에만).
  스키마 36(#1z-26 결정 18): `conversations.memo`(TEXT — NULL = 없음, 이 PC 에만 · 상대 · 관람자에 보내지 않음) — `chat::memo(id) -> Option<Option<String>>` · `set_memo(id, memo | None)` · `run_opts::clean_memo`(공백뿐 = 지움 · `MEMO_MAX` 4000자).
  이 판부터 새 에이전트(`agents::add`) · 새 상대(`peers::upsert` INSERT) · 새 그룹(`groups::add`) · 새 필터의 처음 색 = `white`(있던 행 색은 그대로).
  스키마 33(한 트랜잭션): `agents.browse`(INTEGER NOT NULL, 기본 0 — 있던 에이전트 끔). `agents::set_browse(conn, id, on)` — 세대 · 세션 그대로.
  스키마 32(한 트랜잭션): 내장 아이콘 세트 교체 — 세트 밖 에이전트 아이콘(옛 동물 · 빈 값) → id 순 `pick_icon`, 세트 밖 타일 `set:`(옛 장비 그림) → 나 → 상대 → 그룹 차례 `run_opts::pick_tile_icon`, 올린 그림 · 없음 그대로.
  스키마 31(한 트랜잭션): `agents.icon`(TEXT NOT NULL, 기본 `''`) — 더한 뒤 있던 에이전트를 id 순으로 `pick_icon`(세트 크기까지 겹치지 않음)으로 한 번 정해 저장.
  스키마 30(#1z-20, 한 트랜잭션): 색인 `outbox_msg(msg_id)`(글마다 보내기 줄 — `outbox::for_message`) · `messages_conv_lc(conversation_id, lc, uuid)`(대화 안 순서 끝 글).
  스키마 29(#1z-15, 한 트랜잭션): `peers.color` · `groups.color`(TEXT NOT NULL — 이 PC 의 타일 색, `agents::ICON_COLORS` 열쇠) — 더한 뒤 있던 행은
  `run_opts::TILE_COLOR_RANDOM`(SQL `abs(random()) % 6`)으로 한 번 정해 저장(스키마 35 전까지는 새 상대 · 새 그룹도 같은 식 — 지금은 흰색, 다시 hello 갱신은 색 그대로).
  `peers::set_color` · `groups::set_color`(값 검사 `run_opts::clean_tile_color` — 여섯만), '나' = 설정 `me_color`(`run_opts::ME_COLOR_KEY`, 빈 · 틀린 값 = 흑연 — `me_tile` 셋째 값).
  스키마 18 의 옛 그룹 옮기기는 그 때 표에 직접 INSERT 한다(`groups::add` 는 지금 표 — 색 열 — 를 가정).
  스키마 28(#1z-10, 한 트랜잭션): `conversations.cmd`(TEXT — 이 PC 가 그 대화에서 띄운 마지막 에이전트 실행 명령, 있던 대화 NULL) · `conversations.cmd_at`(INTEGER).
  `chat::set_cmd(conn, id, cmd, at)` · `chat::info(conn, id) -> ConvInfo{created_at, last_at, compacts, last_compact_at, clears, cmd, cmd_at}`(압축 = `compact` · `auto_compact`,
  비우기 = `clear` — `state = 'done'` 만). 명령 열은 `CONV_COLS` · `Conversation` 밖(목록 · 상대 프레임에 싣지 않는다).
  스키마 27(#1z-9, 한 트랜잭션): `agents.engine`(TEXT NOT NULL DEFAULT 'claude' — 있던 에이전트는 Claude Code, 등록 뒤 바꾸지 않음 · `agents::ENGINES`) ·
  `agents.skip_git`(INTEGER NOT NULL DEFAULT 1 — Codex `--skip-git-repo-check`, `set_skip_git` 은 세대 · 세션 그대로).
  스키마 26(#1z-7, 한 트랜잭션): `agents.color`(TEXT NOT NULL DEFAULT 'agent-tile' — 있던 에이전트는 기본 색, 화면 표시만).
  스키마 25(#05-3, 한 트랜잭션): `agents.shell`(INTEGER NOT NULL DEFAULT 0 — 있던 에이전트는 끔, 읽기 전용 도구만).
  스키마 24(#05-2, 한 트랜잭션): `agents.parent_read`(INTEGER NOT NULL DEFAULT 0 — 있던 에이전트는 끔, 지금까지와 같은 범위).
  스키마 23(#1y, 한 트랜잭션): `messages.req_archived`(NULL = 자동 대상 · 1 = 손으로 archive · 0 = 손으로 해제 — 자동 제외). `chat` — `ARCHIVE_DAYS`(7) ·
  `archived_sql(alias)`(`{m}.req_state = 'done'` + 손 표시, 없으면 `coalesce(req_at, created_at)` 가 7일 지남 — SQL 쪽) · `Message.req_archived: Option<bool>` + `Message::archived(now)`
  (같은 규칙 — Rust 쪽, 메시지 JSON) · `unix_now()` · `set_req_archived(id, on) -> 바꿨나`(사람 요청 글 · 공유 사본 아님, `on` 은 완료일 때만) · `set_req_state` 는 상태가 바뀌면
  `req_archived = NULL` · `req_counts` 의 `done` · `total` 은 archive 제외 + `ReqCounts.archived` · `messages_page(conn, scope, before, since, limit)` ·
  `peer_message_counts(conn, scope, since)`(`created_at >= since` — 주고받은 메시지 기간). `run_opts` — `PEER_WEEKS_KEY`(`ui_peer_weeks`) · `PEER_WEEKS_DEFAULT`(4) ·
  `PEER_WEEKS_MAX`(12) · `peer_weeks(conn)`(없거나 1 ~ 12 밖이면 4).
  스키마 22(#1x 적대적 평가 R1, 한 트랜잭션): `messages.id` AUTOINCREMENT(스키마 21 방법 — 순번 = 글 · 글 번호를 가리키는 `relay_events.message_id` · `outbox.msg_id` ·
  `cli_tx.message_id` · `read_id` · `activity_seen_msg` · `sent_upto` 최대, `messages_by_conv` 색인 다시) · `gone_msgs(uuid PK, conversation_id)`(`clear_conversation` 이 지운 글 uuid ·
  `mark_gone` 이 적용한 `Clear` id — `gone` 으로 확인). 스키마 21(#1w, 한 트랜잭션): `conversations.id` AUTOINCREMENT(스키마 17 방법 — 순번 = 대화 · 딸린 표 `conversation_id` · `outbox.conv_id` 최대) ·
  `left_at` · `peer_left_at` · `left_convs(uuid, peer_id, at)` 묘비 · `group_peers` → `group_convs`(그 상대의 지금 대화) 뒤 DROP. `chat` — `Conversation.left_at` ·
  `peer_left_at` · `closed()` · `LEFT`("left") · `left(uuid, peer)`(나간 대화 · 묘비, 사본 아님) · `running(conv)` · `leave(conv)`(대기 글 · 보낸 뒤 기다리는 내 글 →
  `error` + `left`, 자동 왕복 끔, `left_at` 은 처음 값) · `set_peer_left(conv)`(같이 닫고 `peer_left_at`) · `delete_conversation(conv)`(딸린 표 전부 · 끝 알림 행은 떼어 남김 ·
  사본이 아니면 묘비 · 표시 낮추기 `lower_marks` — `delete_message` 와 같이 씀). `outbox::LEAVE` · `share::forget_peer` 가 나가기 행도 지운다.
  #1x(스키마 그대로 21): `chat::clear_conversation(conv) -> 있었나`(기록 삭제 — 글 · 그 글의 `cli_tx` · `relay_events`(대화 · 글) · 그 글의 outbox 행 · `agent_sessions` ·
  `ctx_seeds` 를 지우고 `session = NULL` · `relay_on = 0` · `relay_count = 0`, `lower_marks`. 대화 행 · 제목 · 그룹 · 즐겨찾기 · 공유(`shares`) · 자동 왕복 설정은 남긴다 ·
  묘비 없음 · 부르는 쪽 트랜잭션, 없는 대화면 거짓 — 북마크 · 내 활동 · 요청 항목은 글 행과 함께 사라진다) · `busy(conv)`(실행 중 · 대기 글 — 기록 삭제를 막는다:
  대기열이 지운 글을 찾지 않게) · `empty(conv)`(글 0 — 세션 생성으로 연 대화의 첫 글) · `waiting_requests(limit) -> (Vec<(상대 id, 본문)>, 대기 수)`(받은 요청 중
  대기 · 상태 없음, 최신부터 — 받은 요청 알림 본문). `outbox::CLEAR`(`clear` — 상대 앞 `Clear`, `conv_id` 없이 적어 다음 비우기가 지우지 않게).
  스키마 20(#1o, 한 트랜잭션): `shares(conversation_id, peer_id, sent_upto, created_at)` · `conversations.share_other` · `share_dir` · `share_ended` ·
  `watchers` · `messages.owner`, `MINE_BY_DIR` `'shared' → 0`. `share` 모듈 — `MAX_WATCHERS`(5) · `watchers` · `add` · `remove` · `set_sent` · `forget_peer`(페어링
  해제 — `peers::remove` · `remove_spki` 가 부름) · `own_by_uuid` · `copy` · `open_copy` · `upsert`(사본 글 — mine 0 · exec 0 · request 0, 이 사본 것만 덮어씀) ·
  `delete` · `end` · `set_watched` · `watched`. `outbox::SHARE` · `SHARE_NOTICE`. 끝 글 지우기는 `shares.sent_upto` 를 낮춘다(id 재사용). `settings::AUTO_COMPACT_KEY` · `auto_compact()` · `CONTEXT_LIMIT`(1M) ·
  `AUTO_COMPACT_AT`(800k).
- `instance::InstanceLock::acquire(path)` → `Acquired::Primary(lock)` | `Secondary`(`WouldBlock` 은 50 ms 간격 4번까지 다시 — `is_held` 와의 경쟁).
  `InstanceLock::is_held(path)`(#1n — 잠깐 잡아 보고 바로 놓기) · `write_pid(path)`(이 프로세스) · `read_pid(path)`. `InstanceInfo { port, token }` 의
  `write` · `read`(hex 토큰만 받음).

## 사용 예

```rust
let paths = Paths::under(Paths::default_root().unwrap());
paths.ensure()?;
FileLogger::install(&paths.log_file(), log::LevelFilter::Info)?;
match InstanceLock::acquire(&paths.lock_file())? {
    Acquired::Primary(lock) => { /* 서버 시작, lock 은 종료 직전까지 보관 */ }
    Acquired::Secondary => { /* instance.json 으로 핸드오프 */ }
}
```

## 금지 사항

- 데이터 루트 밖(실행 파일 폴더 · 현재 폴더)에 쓰지 않는다.

## browse — 에이전트 폴더 보기(#1z-24)

- `browse::resolve(folder, rel)` — `rel`(`/` 구분 상대 경로, 빈 문자열 = 폴더 자신)을 **해석**한다: 성분마다 부모 `read_dir` 이름과 글자 그대로 같은 것만 따라가고(`..` · 끝 점 · 끝 공백 ·
  8.3 짧은 이름 · `:` 대체 스트림 · 장치 이름이 여기서 걸림), 단계마다 링크(symlink · junction — `is_symlink` · 이름 대리 reparse point)면 거절, 끝에서 정규화 경로가 폴더 아래인지 다시 본다.
  숨김(`browse::hidden` — `.git` · `.env` · `.env.*` · `*.pem` · `*.key` · `*.pfx` · `*.p12` · `id_rsa*` · `id_ed25519*` · `.npmrc` · `.pypirc` · `credentials*` · `secrets*`, 대소문자 무시)은 경로에 있으면 거절.
- `browse::list(folder, rel) -> Listing{entries, more}` — 폴더 먼저 · 이름순(대소문자 무시), `MAX_ENTRIES`(1,000)까지. 숨김 · 링크 · 경로로 부를 수 없는 이름은 빠진다.
- `browse::read_chunk(folder, rel, offset, expect) -> Chunk{size, mtime(ns), offset, data}` — `CHUNK`(32 KiB) 까지, `MAX_FILE`(1 MiB) 넘으면 `TooLarge`, `expect`(앞 조각 크기 · 수정 시각)와 다르거나 위치가 크기를 넘으면 `Changed`.
- 오류 `BrowseError::{Off, Denied, TooLarge, Changed, OldPeer, Io}` → 코드 `files_off` · `files_denied`(밖 · 숨김 · 없음 · 링크를 한 코드로) · `too_large` · `changed` · `old_peer` · `retry`.
  폴더 자체가 에이전트 폴더로 쓸 수 없는 곳(`paths::agent_folder_problem` — 데이터 루트 · 네트워크)이거나 없으면 `Off`.

## rail_folders — 레일 필터(#1z-25 · 화면 이름 '필터' #1z-26)

- 이 PC 에만 있는 상대 · 그룹 타일 보기 묶음(화면 이름 '필터' — 내부 이름 · API · 표는 rail folder 그대로) — 스키마 34 `rail_folders(id, name UNIQUE, pos, open)` + 35 `color` · `rail_folder_items(kind, item_id, folder_id, PRIMARY KEY(kind, item_id))`(한 타일 한 폴더).
- `list` · `by_id` · `clean_name`(그룹 규칙 1 ~ 40자, 문구 "필터 이름은 …") · `name_taken` · `add`(끝 자리 · 펼친 채 · 흰색) · `rename` · `set_open` · `set_color`(값 검사 `run_opts::clean_tile_color` — 일곱) · `remove`(소속도) · `put(kind, item, folder | None)`(넣기 = 옮기기 · 빼기, 모르는 종류 · 없는 타일 · 없는 폴더 `Err`) ·
  `forget(kind, item)` — `peers::remove` · `remove_spki` · `groups::remove` 가 부른다(폴더는 남음). 폴더 순서 = `groups::reorder(Order::RailFolders)`.

