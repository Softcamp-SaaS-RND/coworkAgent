# Stage 1 — 백엔드 테마 확장 · 웹UI 로직 · 설정 옵션 · 버전

## 목표
5종 화면 테마(`light` · `dark` · `paper` · `slate` · `sage`)를 Rust 설정 검증(`an-core` · `an-app`), 웹UI 테마 적용 로직(`logic/settings.js` · `shell.js`), 설정 드롭다운(`index.html`), 크레이트 버전(`1.4.13`)에 반영한다.

## 산출 파일
- `crates/core/src/run_opts.rs`: `THEMES` 5종 확장 및 `theme_rules` 단위 테스트 추가
- `crates/app/src/notify.rs`: `ui_theme` 오류 문구를 `run_opts::THEMES.join(" · ")`로 동적 생성
- `crates/app/web/js/logic/settings.js`: `THEMES` 상수 및 `resolveTheme(theme)` 추가
- `crates/app/web/js/shell.js`: `applyTheme`이 `resolveTheme` 호출
- `crates/app/web/index.html`: `<select id="ui_theme">` 5종 옵션 반영(`light` 기본 첫 번째)
- `crates/app/tests/ux_api.rs`: `theme_setting_persists` 5종 저장 · 재접속 복원 · 잘못된 값 400 검증 확장
- `crates/{core,net,agent,app}/Cargo.toml`: 버전 `1.4.12` → `1.4.13`

## 설계 결정
- `notify.rs`의 `ui_theme` 검증 실패 문구를 하드코딩 대신 `run_opts::THEMES`에서 생성해 단일 정본(`run_opts.rs`)과 어긋나지 않게 했다.
- `shell.js`의 `applyTheme` 분기를 `js/logic/settings.js`의 순수 함수 `resolveTheme`로 분리해 DOM 없는 `node --test`에서도 테마 허용/기본값 fallback을 검증할 수 있게 했다.

## 테스트 결과
- `cargo test -p an-core run_opts::tests::theme_rules`: 1 passed, 0 failed
- `cargo test -p coworkagent-app --test ux_api theme_setting_persists`: 1 passed, 0 failed
- `cargo clippy --workspace --all-targets -- -D warnings`: 경고 0
- `node --test --test-reporter=tap "crates/app/web/*.test.mjs"`: 208 passed, 0 failed
- `python tools/check_code_tidy.py`: PASS (제품 원본 126개 · 이력 표식 0)
- `cargo test --workspace`: 전체 통과 (exit code 0, 실패 0)

## 다음 단계
- Stage 2: `app.css` 라이트 레일 밝은 톤 개선 · `paper`/`slate`/`sage` 디자인 토큰 추가 · `ux_literals.rs` 5종 전수 대비 테스트 · `view.test.mjs` 단위 테스트
