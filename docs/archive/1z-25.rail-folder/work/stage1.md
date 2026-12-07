# stage1 — core · API(스키마 34 · rail_folders · 폴더 API)

## 목표

plan "stage 1" — 폴더 저장 · 소속(한 타일 한 폴더) · 삭제 경로 · API · 폴더 순서(E1 · E2 · E5 · E6).

## 산출 파일

- `crates/core/src/rail_folders.rs`(신규) · `lib.rs` · `db.rs`(스키마 34 — `rail_folders` · `rail_folder_items`) · `groups.rs`(`Order::RailFolders` · 그룹 삭제 때 소속 지움) · `peers.rs`(상대 삭제 두 경로 소속 지움)
- `crates/app/src/rail_folders_api.rs`(신규) · `lib.rs` · `chat_api/mod.rs`(합침) · `groups_api.rs`(order 문구)
- 시험: `crates/core/tests/rail_folders.rs`(5) · `crates/app/tests/rail_folders_api.rs`(3) · 스키마 번호 단정(`paths.rs` · `store.rs`)

## 설계 결정

- 한 타일 한 폴더 = 소속 표 키 `(kind, item_id)` — 넣기는 `ON CONFLICT … DO UPDATE`(다른 폴더면 옮김).
- 외래 키를 켜지 않는 DB(그룹과 같음) — 폴더 · 상대 · 그룹 삭제 경로에서 소속을 함께 지운다(`forget`).
- 이름 규칙은 그룹 `clean_name` 재사용(문구만 "폴더"), 같은 이름은 409(+ 표 UNIQUE).

## 테스트 결과

- `cargo test -p an-core --test rail_folders` → `ok. 5 passed` · `cargo test -p coworkagent-app --test rail_folders_api --test groups_api` → `3 passed` · `17 passed`

## 다음 단계

stage 2 — 레일 화면.
