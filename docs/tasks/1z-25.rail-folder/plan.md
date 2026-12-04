# plan — 1z-25.rail-folder

의도 · 결정 정본은 [intent](intent.md)(승인 2026-12-04, 결정 1 ~ 14). 유형 = 추가개발(닿는 곳 실측 · 바뀌면 안 되는 것도 gate). 착수 = 1z-24 종결 뒤(결정 14).

## 목표

레일에 이 PC 에만 있는 **폴더**(상대 · 그룹 타일 보기 묶음)를 둔다 — '나' 바로 아래 폴더 묶음, 누르면 그 자리에서 펼침 / 접힘, 타일 메뉴 · 끌어 놓기로 넣고 메뉴로 뺀다.

### 성공 기준(intent 사본)

- A1: "+ 폴더" 로 만들기(1 ~ 40자 · 같은 이름 금지) · 이름 바꾸기 · 삭제(안의 타일은 원래 묶음으로).
- A2: 타일 메뉴 "폴더로 옮기기 ▸" · 폴더 타일에 끌어 놓기로 넣기, "폴더에서 빼기" — 한 타일 한 폴더, '나' 제외.
- A3: 폴더 타일 누름 = 그 자리 펼침 / 접힘(기억), 사이드바 범위 그대로, 폴더에 든 타일은 원래 묶음에 없음.
- A4: 폴더 묶음 = '나' 바로 아래(타일 순서 설정 무관) · 폴더끼리 끌어 순서, 폴더 안 = 상대 먼저 · 그룹 뒤 · 각자 레일 순서, Alt + ↑ / ↓ 는 폴더 안 같은 종류끼리.
- A5: 접힌 폴더 배지 = 안 읽음 합, 고른 타일이 접힌 폴더 안이면 폴더에 고름 표시, 빈 폴더 펼침 = "비어 있음".
- A6: 상대 연결 삭제 · 그룹 삭제 = 소속만 지움(폴더 남음), 스키마 34 업그레이드에 기존 데이터 그대로.
- A7: 폴더를 쓰지 않으면 레일 모양 · 순서 · 끌기 · 타일 메뉴 그대로, 피어 프로토콜 · D37 그룹 그대로.

## 실측(plan 작성 시 — 기준 `7bafd38`)

| 닿는 곳 | 파일:줄 | 사실 |
|---|---|---|
| 레일 DOM | `crates/app/web/index.html:47-61` | `#rail_me` → `#rail_pcs` · `#rail_add` → `#rail_sep` → `#rail_groups` · `#rail_group_add` → `#rail_settings` |
| 레일 그리기 | `crates/app/web/js/rail.js:24-29 · 50-133`(373줄) | `applyRailOrder`(두 묶음 앞뒤), `renderRail` 서명 비교(`unchanged`), `drawRailTiles` — 타일 `data-drag="peer"/"group"` · `data-id` |
| 끌기 · 한 칸 옮기기 | `crates/app/web/js/drag.js:163-265`(265줄) | `tileGrab` = 같은 `data-drag` 타일 사이, `stepMove` = 같은 `data-drag` + `data-section`(대화 줄이 쓰는 절 구분) — 폴더 안 타일에 `data-section="folder:{id}"` 를 달면 "폴더 안 같은 종류끼리" 가 그대로 된다 |
| 순서 저장 | `crates/app/src/groups_api.rs:42-57 · 188` · `crates/core/src/groups.rs:202` | `PUT /api/order`(종류 · ids) — 상대 · 그룹 순서는 그대로 쓰고 폴더 순서 종류를 더한다 |
| 그룹 저장 선례 | `crates/core/src/groups.rs:51-157`(이름 검사 `clean_name` · `name_taken` · `remove`) | 이름 1 ~ 40자 · 같은 이름 금지 규칙 재사용 |
| 상대 · 그룹 삭제 | `crates/core/src/peers.rs:136-160` · `groups.rs:148` | 소속 행은 외래 키 대신 삭제 경로에서 함께 지운다(또는 `ON DELETE CASCADE`) |
| 타일 메뉴 | `crates/app/web/js/tiles.js:162-`(340줄) | 타일 편집 · 이미지 지우기 · 그룹 삭제 · 위로 / 아래로 — "폴더로 옮기기 ▸" · "폴더에서 빼기" 추가 |
| 레일 CSS | `crates/app/web/app.css:304-341 · 704 · 720` | `.rail-btn` 40px · 작게 모드(가로 레일 — `@media`) |
| 스키마 | `crates/core/src/db.rs:5` | 33 → 34 |
| 레일 순서 설정 | `crates/core/src/run_opts.rs:17-19` | `ui_rail_order` — 폴더 묶음은 무관(결정 12) |

바뀌면 안 되는 값(A7): 폴더 0개일 때 레일 DOM 순서 · `data-drag` 값 · 타일 메뉴 항목(폴더 항목 제외) · `PUT /api/order` 의 상대 · 그룹 동작 — 기존 시험(`groups_api` · `ux_api` · `view.test.mjs` 레일 · 순서 시험) 그대로 통과.

## 설계

- **저장**(스키마 34): `rail_folders(id, name UNIQUE, pos, open)` · `rail_folder_items(kind 'peer'|'group', item_id, folder_id, PRIMARY KEY(kind, item_id))` — 한 타일 한 폴더가 키로 강제된다.
  상대 · 그룹 삭제 · 폴더 삭제 때 소속 행을 함께 지운다. `an_core::rail_folders`(새 모듈 — `list` · `add` · `rename` · `remove` · `set_open` · `put(kind, id, folder | None)` · `reorder`).
- **API**: `GET/POST /api/rail-folders` · `PATCH/DELETE /api/rail-folders/{id}`(이름 · 펼침) · `PUT /api/rail-folders/items`(`{kind, id, folder: null|id}`) · `PUT /api/order` 에 종류 `rail_folder`.
  `GET /api/peers` · `GET /api/groups` 는 그대로(소속은 폴더 목록 응답에 `items`).
- **화면**: `index.html` `#rail_me` 다음 `#rail_folders` · `"+ 폴더"` 단추. `js/logic/rail.js` 에 순수 함수 — 폴더 소속으로 타일 나누기(`splitByFolder`) · 폴더 배지 합 · 고름 표시 판정 · 이름 검사(node 시험).
  `rail.js` 는 폴더 타일(`data-drag="rail_folder"`) · 펼친 안 타일(`data-section="folder:{id}"`, 상대 먼저 · 그룹 뒤), 원래 묶음은 폴더에 든 타일을 뺀다.
  끌어 놓기: `tileGrab` 이 놓는 자리 밑이 폴더 타일이면 넣기(`PUT …/items`) — 같은 종류 사이 자리 옮기기는 그대로. 키보드 대체 = 타일 메뉴 "폴더로 옮기기 ▸".
  폴더 메뉴(우클릭 · 메뉴 키) = 이름 바꾸기 · 삭제 · 위로 / 아래로. 모양 = 결정 10(크게 — 바탕 상자, 작게 — 들여쓰기), 폴더 그림 고정.
- **버전** 1.4.10(결정 14).

### stage

1. **core · API** — 스키마 34 · `rail_folders` 모듈 · 삭제 경로 · API · `PUT /api/order` 종류. 시험: E1 · E2 · E6.
2. **화면** — 레일 폴더 묶음 · 펼침 · 메뉴 · 끌어 넣기 · 모양 · `logic/rail.js` 함수. 시험: E3 · E4 · E5.
3. **문서 · 버전 · 실 화면** — 1.4.10, 사용자 가이드 · 매뉴얼 · masterPlan D37 옆 새 D(레일 폴더). E7 ~ E10.

## 영향 범위 · 위험

- 끌기 코드(`drag.js tileGrab`)에 "폴더 위에 놓기" 분기가 더해진다 — 같은 종류 사이 옮기기 회귀가 가장 큰 위험(E8 · 기존 시험).
- 레일 다시 그리기 서명(`renderRail`)에 폴더 · 펼침을 넣지 않으면 갱신이 빠진다(1z-21 · 1z-22 리뷰 지적 유형) — 서명에 폴더 목록 · 소속 · 펼침 포함.
- 가로 레일(좁은 화면) · 작게 모드에서 펼친 폴더 모양은 CSS 만으로 — 실 화면 확인(E9).

## 평가 항목

- [ ] E1: A1·A6 저장 — 스키마 34 · 폴더 만들기 · 이름 규칙(0 · 1 · 40 · 41자, 같은 이름) · 이름 바꾸기 · 삭제(소속 지움) · 한 타일 한 폴더 · 상대 · 그룹 삭제 시 소속만 지움 · 업그레이드에 기존 행 그대로
  CHECK: cargo test -p an-core --test rail_folders
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E2: A1·A2·A4 API — 만들기 · 이름 바꾸기 · 삭제 · 펼침 저장 · 넣기 · 빼기 · '나' · 없는 타일 · 없는 폴더 거절 · PUT /api/order rail_folder
  CHECK: cargo test -p coworkagent-app --test rail_folders_api
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E3: A3·A4·A5 화면 로직 — 폴더 소속으로 나누기(폴더 안 상대 먼저 · 그룹 뒤 · 레일 순서) · 원래 묶음에서 빠짐 · 배지 합 · 접힌 폴더 고름 표시 · 빈 폴더
  CHECK: node --test --test-reporter=tap crates/app/web/view.test.mjs
  EXPECT: /# fail 0/
  EVIDENCE: pending
- [ ] E4: A2·A4 끌기 · 한 칸 옮기기 — 폴더 안 타일 data-section 으로 같은 종류끼리만, 폴더 위 놓기 = 넣기(문구 · literal)
  CHECK: cargo test -p coworkagent-app --test ux_literals literal
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E5: A3 펼침 기억 — 다시 그려도 · 다시 열어도 펼침 그대로(API 왕복)
  CHECK: cargo test -p coworkagent-app --test rail_folders_api open_
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E6: A7 바뀌면 안 되는 것 — 그룹 · 순서 · 레일 기존 시험 그대로
  CHECK: cargo test -p coworkagent-app --test groups_api --test ux_api
  EXPECT: /test result: ok. [1-9][0-9]* passed; 0 failed/
  EVIDENCE: pending
- [ ] E7: A1·A2·A3·A4·A5·A7 실 화면 — 크게 · 작게 · 가로 레일(좁은 화면) · 라이트 · 다크에서 만들기 · 넣기(메뉴 · 끌기) · 빼기 · 펼침 · 배지 · 고름 표시 · 폴더 순서 끌기, 폴더 없을 때 지금과 같음
  EVIDENCE: pending
- [ ] E8: 회귀 없음 — 워크스페이스 시험 전부(환경 실패 시험 하나 건너뜀)
  CHECK: cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root
  EXPECT: /test result: ok/
  EVIDENCE: pending
- [ ] E9: 경고 0 · 코드 정리 · 크레이트 경계 · 웹 시험 전부
  CHECK: cargo clippy --workspace --all-targets -- -D warnings && python tools/check_code_tidy.py && python tools/check_crates.py && node --test --test-reporter=tap "crates/app/web/*.test.mjs"
  EXPECT: /# fail 0/
  EVIDENCE: pending

## 개정 기록

- 없음
