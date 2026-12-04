# stage1 — core · net(경로 해석 · 스키마 33 · 피어 요청 2종 · Pong 구조체)

## 목표

plan "stage 1" — `an_core::browse`(경로 해석 · 목록 · 조각 읽기 · 숨김 · 오류 코드), 스키마 33 `agents.browse`, 피어 요청 `Files` · `FileRead` + `Pong.files`,
`pong()` 자리 튜플 → `Caps` 구조체, `node.rs` 1,000줄 상한 대응(E1 · E2 · E7).

## 산출 파일

- `crates/core/src/browse.rs`(신규) · `crates/core/src/lib.rs` · `crates/core/src/agents.rs`(`browse` 열 · `set_browse`) · `crates/core/src/db.rs`(스키마 33)
- `crates/net/src/proto.rs`(`Request::Files` · `Request::FileRead` · `Response::Files` · `Response::FileChunk` · `FileEntry` · `Pong.files` · `conv()` · `ids_ok()` · base64 조각) · `crates/net/Cargo.toml`(`base64`)
- `crates/net/src/node.rs`(처리기 목록 두 곳 · Pong `files: true`) · `crates/net/src/node/caps.rs`(신규 — `Caps` · `caps()` · `knows_*` · `ping` · `announce` 이동)
- 시험: `crates/core/tests/browse.rs`(신규 11) · `crates/core/tests/store.rs`(`browse_option_default_off_and_keeps_generation`) · `crates/core/tests/paths.rs`(스키마 번호 단정 2곳) ·
  `crates/net/tests/remote_input.rs` · `crates/agent/tests/context.rs`(Pong 리터럴에 `files: false`)

## 설계 결정

- 경로 = 성분마다 부모 `read_dir` 이름과 글자 그대로 같은 것만 따라감 + 단계마다 링크 거절(`is_symlink` — Windows 이름 대리 reparse point 포함) + 끝 정규화 비교. 폴더 안을 가리키는 junction 도
  링크 검사로 거절됨을 시험으로 확인(정규화 비교만으로는 통과했을 경우).
- 밖 · 숨김 · 없음 · 링크 = `files_denied` 한 코드. 폴더 자체 문제(없음 · 데이터 루트 · 네트워크) = `files_off`.
- `node.rs` 984 → 920줄: Pong 묶음을 하위 모듈 `node/caps.rs` 로(동작 무변경). `knows_*` 는 `Caps` 필드 이름으로 꺼낸다.
- 스키마 33 은 열 하나 추가(있던 에이전트 끔) — 업그레이드 전 사본은 기존 `backup_path` 규칙 그대로.

## 테스트 결과

- `cargo test -p an-core --test browse` → `test result: ok. 11 passed; 0 failed`
- `cargo test -p an-core --test store browse_` · `--test paths` → ok(31 passed)
- 환경 실패 시험 `existing_and_new_children_follow_root`(#1z-21 원장 E10)는 이번 변경 전부터 실패 — 건너뜀(E10 CHECK 보정).

## 다음 단계

stage 2 — 원격 처리기 · Chat 호출 · 앱 API([stage2](stage2.md)).
