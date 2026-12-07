# stage1 — core · API · update 시험 고정값

## 목표

plan "stage 1" — 스키마 35 · 처음 색 흰색 · 레일 폭 설정 · 필터 색 · 대화 글자색 · 페어링 해제 상대 기록 지우기 API · `update` 시험 고정값(E1 · E2 · E5 · E6 · E7).

## 산출 파일

- `crates/core/src/db.rs`(스키마 35 — `rail_folders.color` · `conversations.title_color`) · `rail_folders.rs`(색 · `set_color` · 문구 "필터") · `agents.rs` · `peers.rs` · `groups.rs`(새 행 흰색) · `run_opts.rs`(`RAIL_WIDTH_KEY` · `RAIL_WIDTHS` · `rail_width` · `clean_title_color`)
- `crates/core/src/chat/conversation.rs`(`set_title_color` · `forget_peer_convs` · `Marks` · 목록 `title_color`) · `chat/mod.rs`(`Summary.title_color`)
- `crates/agent/src/chat/lifecycle.rs`(`Chat::forget_unpaired`)
- `crates/app/src/notify.rs`(`ui_rail_width`) · `rail_folders_api.rs`(PATCH `color`, 문구 "필터") · `chat_api/conversation.rs`(PATCH `title_color` · `forget_unpaired`) · `chat_api/mod.rs`(목록 `title_color` · `POST /api/peers/{id}/forget`)
- 시험: `crates/core/tests/ui_minor.rs`(5, 신규) · `crates/app/tests/ui_minor_api.rs`(4, 신규) · `crates/app/tests/update.rs`(고정값 `PE\0\0` 복구 + `fixture_is_native_exe`)
- 바뀐 기존 시험(plan 표): `core/tests/paths.rs`(스키마 35 · 새 행 흰색 — `schema29_tile_color` · `icon_color_white` 포함) · `core/tests/rail_folders.rs`(문구 · 스키마 단정) · `app/tests/chat_api.rs` · `app/tests/ux_api.rs`(새 상대 흰색 · PATCH 응답 `title_color` 키) · `agent/tests/conv_clear.rs`(`marks` 세 값)

## 설계 결정

- 페어링 해제 기록 지우기는 `an-agent` `Chat` 메서드(한 트랜잭션) — 상대 행이 있으면 409(`AlreadyExists`), 그 상대 대화에 도는 실행이 있으면 409(`ResourceBusy`). 대화마다 기존 `delete_conversation` 을 쓰고, 그 뒤 그 상대 id 의 남은 `outbox` · `left_convs` 를 지운다(상대 id 는 AUTOINCREMENT 라 다시 쓰이지 않는다). 상대에 알리지 않는다.
- 대화 글자색 = 아이콘 색 여섯(흰색 제외) 또는 기본(`NULL`); 빈 문자열 = 지움. PATCH 응답 키는 `id · title · starred` 에 `title_color` 를 더한다(기존 키 유지).
- `ui_rail_width` 는 없거나 범위 밖이면 `null`(웹이 기본 폭).
- `marks` 반환이 세 값이 되어 clippy `type_complexity` — `chat::Marks` 별칭.

## 테스트 결과

- E1 `cargo test -p an-core --test ui_minor` → `ok. 5 passed`
- E2 `cargo test -p coworkagent-app --test ui_minor_api` → `ok. 4 passed`
- E5 `cargo test -p coworkagent-app --test update` → `ok. 14 passed; 3 ignored`(고정값에 NUL 바이트 대신 `\0` 이스케이프 — 파일에 날 NUL 0개 확인)
- E7 `cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root` → 실패 0
- `cargo clippy --workspace --all-targets -- -D warnings` → 경고 0 · `tools/check_code_tidy.py` PASS · `tools/check_crates.py` violations=0
- 참고: 첫 workspace 실행에서 `LNK1201`(pdb 쓰기 실패)로 `models_tools` 링크 실패 — 남은 pdb · exe 지운 뒤 재실행 통과(코드 원인 아님).

## 다음 단계

stage 2 — 웹: 레일 폭(자석 제거 · 저장) · 필터 화면(이름 · 아이콘 · 연필 상자) · 완료 알림 제거.
