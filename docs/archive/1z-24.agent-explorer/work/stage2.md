# stage2 — agent · app(원격 처리기 · 보는 쪽 상한 · API)

## 목표

plan "stage 2" — 상대 요청 처리(조건 · 로그 · 변경 신호 제외), `Chat::conv_files` · `Chat::conv_file`(보낸 대화 = 원격, 받은 대화 = 로컬), 앱 API 2개 · 에이전트 `browse` API(E3 · E4 · E5).

## 산출 파일

- `crates/agent/src/chat/files.rs`(신규) · `crates/agent/src/chat/mod.rs` · `crates/agent/src/chat/inbound.rs`(분기 · 변경 신호 제외)
- `crates/app/src/chat_api/files.rs`(신규 — `GET /api/conversations/{id}/files` · `/file`) · `crates/app/src/chat_api/mod.rs` · `crates/app/src/chat_api/agent.rs`(`browse`)
- 시험: `crates/agent/tests/agent_files.rs`(신규 6) · `crates/app/tests/files_api.rs`(신규 3) · `crates/app/tests/chat_api.rs`(`agent_browse_api`) ·
  `crates/agent/tests/{runner,run_options,codex_live,steps_live,shell_canary,tools_canary}.rs`(구조체 리터럴 `browse: false` 한 줄씩) · `crates/app/Cargo.toml`(dev `tokio-rustls`)

## 설계 결정

- 받는 쪽 조건 = 그 상대와의 받은 대화(`find_open` — 닫힘 · 공유 사본 아님 · `dir = in`) + 에이전트 `browse`. 아니면 `files_off`. 나간 대화는 기존 `left` 확인이 먼저 막고 보는 쪽은 `files_off` 로 읽는다.
- 목록 페이지 = 직렬화 크기 `MAX_FRAME - 1 KiB` 까지 · `next`. 보는 쪽은 1,000개 · `next` 증가 · 이름 형식(`plain_name` · 255자)을 스스로 본다.
- 조각 = 원본 32 KiB base64. 보는 쪽이 크기 1 MiB · 조각 수 32 · 위치 연속 · 크기 / 수정 시각 같음 · 끝 길이 = 크기를 본다(상대 값 불신).
- 텍스트 판정은 앱: UTF-8(BOM 허용) · NUL 없음 → `text`, 아니면 422 `binary`.
- 열람 로그(폴더 주인 PC, `info`) — 목록은 `from = 0` 페이지, 파일은 `offset = 0` 조각에만. 경로는 해석이 끝난 뒤(제어 문자 없음)만 적는다.

## 테스트 결과

- `cargo test -p an-agent --test agent_files` → `ok. 6 passed`(페이지: 한글 60자 이름 1,001개 → 1,000 + more)
- `cargo test -p coworkagent-app --test files_api` → `ok. 3 passed` · `--test chat_api` → `ok. 15 passed`
- `cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root` → 실패 0
- `cargo clippy --workspace --all-targets -- -D warnings` 통과 · `check_code_tidy.py` PASS(최대 925줄) · `check_crates.py` violations=0
- 빌드 환경: 작업 폴더 경로의 한글 때문에 RC.EXE(실행 파일 리소스)가 실패 — `subst Z:` 로 ASCII 경로에서 빌드 · 시험(코드 무관).

## 다음 단계

stage 3 — 웹UI(세부정보 절 · 트리 · 팝업 · 확장자별 렌더링 · highlight.js · 설정 옵션).
