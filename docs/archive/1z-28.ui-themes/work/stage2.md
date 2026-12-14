# Stage 2 — 라이트 레일 개선 · 3종 테마 CSS 토큰 · 전수 대비/리터럴 테스트

## 목표
라이트 테마의 검정 레일을 주변 밝은 톤에 맞게 개선하고, 추천 화면 테마 3종(`paper` · `slate` · `sage`)의 디자인 토큰과 `[data-theme]` 블록을 `app.css`에 추가하며, 5종 테마 전수 WCAG 대비 및 웹UI 단위 테스트를 확장한다.

## 산출 파일
- `crates/app/web/app.css`:
  - 레일 전용 토큰 4개(`--rail-surface`, `--rail-active`, `--rail-border`, `--rail-outline`) 선언 및 레일 선택자 연결
  - 라이트 레일 밝은 톤(`--rail: #EAEBEF`, `--rail-surface: #DFDFE5`, `--rail-text: #52525B`, `--rail-active: #18181B`, `--rail-border: #E4E4E7`, `--rail-outline: #D4D4D8`) 적용
  - 다크 테마 기존 토큰 무변경 + 새 레일 토큰을 기존 다크 값(`#0C0C0E` / `#26262A` / `#FFFFFF`)으로 매핑
  - `paper` · `slate` · `sage` 전체 토큰을 첫 `:root`에 선언하고 `:root[data-theme="paper|slate|sage"]` 블록 추가(`color-scheme` 포함)
- `crates/app/tests/ux_literals.rs`:
  - `token_contrast()`를 5종 테마 × 39쌍 + 카드 테두리 + 말풍선 + 대화 글자색 + 공용 아이콘 = 432 경우 전수 검증으로 확장
  - 레일 내장 그림 윤곽 리터럴(`var(--rail-outline)`) 갱신 및 라이트 레일 · 3종 테마 핵심 리터럴 추가
- `crates/app/web/view.test.mjs`:
  - `ui_themes` 테스트 추가(`THEMES` · `resolveTheme` · HTML `#ui_theme` 옵션 · CSS `[data-theme]` 블록 · 새 레일 토큰 4종 검증)

## 설계 결정
- `--rail-2`는 `'나'` 타일 흑연 기본 색(`.tile-shape.me-tile`, `.rail-btn.me`, `.swatch.rail-2`)으로 유지하고, 펼친 필터 상자(`.rail-folder-body`) 배경은 `--rail-surface`로 분리해 밝은 레일 안에 검정 상자가 뜨는 문제를 방지하면서 `'나'` 타일 회귀를 차단했다.
- 선택된 타일 이름, 펼쳐진 필터 아이콘/테두리, 레일 위 흰색 타일 아이콘은 `--on-dark` 대신 `--rail-active`를 사용해 밝은 레일과 어두운 레일 양쪽에서 4.5:1 이상 대비를 확보했다.
- 넓은 화면(`@media (min-width: 721px)`)의 `#rail`은 `border: 1px solid var(--rail-border)`로 통일해 밝은 테마에서는 사이드바·본문과 같은 `1px` 둥근 판 테두리를 갖고, 다크 테마에서는 `--dark-rail-border: #0C0C0E`로 기존 무테두리 외형을 유지했다.

## 테스트 결과
- `cargo test -p coworkagent-app --test css_tokens`: 3 passed, 0 failed
- `cargo test -p coworkagent-app --test ux_literals`: 5 passed, 0 failed (5종 테마 432쌍 대비 통과)
- `cargo test -p coworkagent-app --test web_assets`: 8 passed, 0 failed
- `node --test --test-reporter=tap "crates/app/web/*.test.mjs"`: 209 passed, 0 failed
- `python tools/check_code_tidy.py`: PASS (제품 원본 126개 · 최대 925줄 · 이력 표식 0)
- `python tools/check_crates.py`: `crates=4 edges=6 violations=0`
- `cargo clippy --workspace --all-targets -- -D warnings`: 경고 0

## 다음 단계
- 실 화면 수동 확인(E8: 브라우저에서 5종 테마 전환 · 밝은 레일 시각 확인)
- `check_gates.py` 기계 판정 및 분리된 적대적 평가자(Codex) 리뷰(`eval.md`)
