# stage2 — 스키마 32

## 목표

[plan](../plan.md) stage 2 — 옛 동물 · Fluent 값을 새 세트로 다시 배정(A2 · A3).

## 산출 파일

- `crates/core/src/db.rs` — 스키마 32(한 트랜잭션): 에이전트 아이콘이 세트 밖이면 id 순 `pick_icon`, 타일 `set:` 이 세트 밖이면 나 → 상대 → 그룹 차례 `pick_tile_icon`.
- `crates/core/src/run_opts.rs` — `pick_tile_icon`(나 · 상대 · 그룹을 함께 세어 가장 적게 쓰인 사람 캐릭터 가운데 무작위).
- 시험 `crates/core/tests/paths.rs` — `schema32_icon_reassign`(동물 19 + 빈 1 에이전트 · Fluent 나 1 · 상대 3 · 그룹 2 · PNG · 없음 · 이미 새 값 1 → 단정 · `v31.bak`), `agent_icon_set_ai`,
  `agents_icons_old_animal_blank`, `schema31_agent_icon`(16 기준) · 스키마 번호 32. `run_opts` 단위 `tile_icon_set_keys`(새 열쇠 · 옛 장비 거절).

## 설계 결정

- 재배정 대상 = 세트 밖 값만(새 세트 값 · PNG · NULL 은 그대로) — 다시 열어도 바뀌지 않음.
- 업그레이드 전 사본은 기존 `backup_before_migration`(`coworkAgent.db.v31.bak`).

## 테스트 결과

- `W:\` 에서 `cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root` rc 0(전부 통과). clippy rc 0 · `check_code_tidy` PASS · node 189 pass · 0 fail.

## 다음 단계

stage 3 — 문서 · 1.4.8 · 실 화면(이 PC 실데이터 업그레이드).
