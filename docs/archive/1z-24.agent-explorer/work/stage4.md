# stage4 — 버전 · 문서

## 목표

plan "stage 4" — 1.4.9, 사용자 가이드 · 개발 매뉴얼 · README 갱신, 전체 검증(E10 · E11), 실 화면(E9)은 사용자 확인으로.

## 산출 파일

- `crates/*/Cargo.toml` · `Cargo.lock` — 1.4.9
- `README.md`(1.4.9 줄) · [사용자 가이드](../../../manual/user/user-guide.md)(§3 옵션 표 · §4.9 에이전트 폴더 보기 · 화면 둘러보기 표) ·
  `docs/manual/dev/{an_core,an_net,an_agent,an_app,web-ui}.md`

## 설계 결정

- 사용자 가이드는 기능 따라 하기 + 경고(폴더 보기를 켜면 상대가 승인 없이 파일 내용을 가져감 — 디버깅 로그에 남음).
- 캡처 그림은 이번에 더하지 않는다(실 화면 확인 E9 와 함께 — 사용자 확인 필요).

## 테스트 결과

- `cargo test --workspace --no-fail-fast -- --skip existing_and_new_children_follow_root` → 실패 0
- `cargo clippy --workspace --all-targets -- -D warnings` 통과 · `check_code_tidy.py` PASS(123개 · 최대 925줄) · `check_crates.py` violations=0 · `check_readme.py` ok
- node 웹 시험 198 pass · 0 fail

## 다음 단계

gate 측정(`check_gates.py`) → 적대적 평가(eval.md) → E9 실 화면 사용자 확인.
