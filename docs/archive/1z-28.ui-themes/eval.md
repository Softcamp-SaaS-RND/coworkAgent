# eval.md — 1z-28.ui-themes 적대적 평가

## 평가 원장

<!-- check_gates.py 산출 — 손으로 고치지 않는다. 단 CHECK 가 없는 수동 gate 의
     EVIDENCE 와 ABANDON 줄은 사람이 적고, 재실행해도 보존된다.
     WEAK 줄은 기계가 매 실행 다시 단다 — 약한 gate 를 셀 수 있게 하는 표시이며
     판정에는 영향이 없다. -->

측정 커밋: d138515a1e5907a8eba575a4c02ff2c8d0247e45

- [x] E1: A1·A2·A3·A4 전체 Rust 워크스페이스 테스트가 통과한다
  CHECK: cargo test --workspace
  EXPECT: test result: ok.
  EVIDENCE: test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

- [x] E2: A2·A4 5종 테마 저장 · 재접속 복원 · 잘못된 값 400 · 기본값 light 유지가 단위/API 테스트로 검증된다
  CHECK: cargo test -p an-core run_opts::tests::theme_rules && cargo test -p coworkagent-app --test ux_api theme_setting_persists
  EXPECT: 1 passed; 0 failed
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 52 filtered out; finished in 0.44s

- [x] E3: A1·A3 5종 테마 전수 WCAG 4.5:1(카드 테두리 3.0:1) 대비 및 CSS 첫 :root 리터럴 규약을 통과한다
  CHECK: cargo test -p coworkagent-app --test css_tokens && cargo test -p coworkagent-app --test ux_literals token_contrast
  EXPECT: 1 passed; 0 failed
  EVIDENCE: test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s

- [x] E4: A1·A2·A4 웹UI 화면 로직(THEMES · resolveTheme · 5종 옵션 · CSS 블록 · 레일 폭 회귀) 단위 테스트가 실패 0건으로 통과한다
  CHECK: node --test --test-reporter=tap "crates/app/web/*.test.mjs"
  EXPECT: # fail 0
  EVIDENCE: # fail 0

- [x] E5: A1·A4 라이트 레일이 밝은 톤으로 개선되고 다크 테마 기존 토큰과 '나' 타일 흑연 기본값이 변경되지 않았다
  CHECK: python -c "c=open('crates/app/web/app.css',encoding='utf-8').read();ok_light='--rail: #EAEBEF;' in c and '--rail-active: #18181B;' in c and '--rail-surface: #DFDFE5;' in c;ok_dark='--dark-rail: #0C0C0E;' in c and '--dark-bg: #111113;' in c and '--dark-accent: #6FB3AC;' in c;ok_me='--rail-2: #27272A;' in c and '--paper-rail-2: #27272A;' in c and '--slate-rail-2: #27272A;' in c and '--sage-rail-2: #27272A;' in c and '.tile-shape.me-tile { background: var(--rail-2); color: var(--on-dark); }' in c;print(f'light_rail={ok_light} dark_unchanged={ok_dark} me_tile={ok_me}')"
  EXPECT: light_rail=True dark_unchanged=True me_tile=True
  EVIDENCE: light_rail=True dark_unchanged=True me_tile=True

- [x] E6: A2 5종 테마 키(light · dark · paper · slate · sage)가 Rust · JS · HTML · CSS 네 계층에서 정확히 일치한다
  CHECK: python -c "import re;rs=open('crates/core/src/run_opts.rs',encoding='utf-8').read();js=open('crates/app/web/js/logic/settings.js',encoding='utf-8').read();html=open('crates/app/web/index.html',encoding='utf-8').read();css=open('crates/app/web/app.css',encoding='utf-8').read();want=['light','dark','paper','slate','sage'];m_rs=re.search(r'THEMES:\s*\[&str;\s*5\]\s*=\s*\[([^\]]+)\]',rs);rs_t=re.findall(r'\"([a-z]+)\"',m_rs.group(1)) if m_rs else [];m_js=re.search(r'export const THEMES\s*=\s*\[([^\]]+)\]',js);js_t=re.findall(r'\"([a-z]+)\"',m_js.group(1)) if m_js else [];m_sel=re.search(r'id=\"ui_theme\"[^>]*>(.*?)</select>',html,re.S);ht_t=re.findall(r'value=\"([a-z]+)\"',m_sel.group(1)) if m_sel else [];cs_t=['light']+re.findall(r':root\[data-theme=\"([a-z]+)\"\]',css);print(f'rs={rs_t==want} js={js_t==want} html={ht_t==want} css={cs_t==want}')"
  EXPECT: rs=True js=True html=True css=True
  EVIDENCE: rs=True js=True html=True css=True

- [x] E7: A4 clippy 경고 0 · 코드 정리 · 크레이트 의존 경계 · 4개 크레이트 버전 1.4.13 일치가 통과한다
  CHECK: cargo clippy --workspace --all-targets -- -D warnings && python tools/check_code_tidy.py && python tools/check_crates.py && python -c "fs=['crates/core/Cargo.toml','crates/net/Cargo.toml','crates/agent/Cargo.toml','crates/app/Cargo.toml'];ok=sum('version = \"1.4.13\"' in open(f,encoding='utf-8').read() for f in fs);print(f'crates={len(fs)} v1413={ok}')"
  EXPECT: crates=4 v1413=4
  EVIDENCE: crates=4 v1413=4

- [x] E8: A1·A2 실 화면 수동 확인 — 5종 테마 전환 시 라이트 · 페이퍼 · 세이지 레일 가독성(타일 · 선택 이름 · 필터 펼침 · 상태 점 · 테두리)과 다크 · 슬레이트 표시 및 새로 고침 후 테마 유지
  EVIDENCE: Antigravity · Windows 11 · coworkAgent v1.4.13(debug, COWORKAGENT_DATA_DIR 격리) + ego-browser(Chromium) — (1차 2026-12-14 08:55, 50c5d09) 5종 테마 순회 전환 · 스크린샷 5장 검수 및 새로고침 유지 확인: light(railBg rgb(234,235,239) · railBorder rgb(228,228,231) · meNameColor rgb(24,24,27)), dark(railBg rgb(12,12,14) · meNameColor rgb(255,255,255)), paper(railBg rgb(234,227,213) · meNameColor rgb(35,31,26)), slate(railBg rgb(11,17,32) · meNameColor rgb(241,245,249)), sage(railBg rgb(226,235,231) · meNameColor rgb(22,36,30)); reload 후 sage 유지; 큰 타일(normal)에서 필터 펼침(.rail-folder-body rgb(223,223,229), folder-shape rgb(24,24,27), empty rgb(82,82,91)) 시각 확인; (2차 2026-12-14 09:04, d138515 흑연 수정 후) 5종 테마 전환 시 기본 '나' 타일(.tile-shape.me-tile) 배경색이 light/paper/slate/sage 모두 rgb(39,39,42)(#27272A), dark rgb(38,38,42)(#26262A)로 보존되고 reload 후 sage 유지됨을 재확인 완료.


WEAK: E8 CHECK 없음 — 수동 gate(사람이 적은 EVIDENCE 로 판정)

## 적대적 평가 라운드 1/2

- 리뷰어: Codex (`gpt-6.1-sol` · `effort: high` · Orca dispatch `ctx_2c668f0b283c`, 외부 worktree `C:/Users/tskim/.claude/skills`, read-only 확인 완료)
- 범위: `93e8559..50c5d09`

### Codex Adversarial Review

```text
# Codex Adversarial Review

Target: branch diff against 93e8559
Verdict: needs-attention

라운드 1/2: A4·결정 2의 흑연 기본 색 보존을 위반하며 E5가 이를 놓친다. 고정 범위 정적 검토 결과이며 빌드·테스트·실 화면은 재실행하지 않았다.

Findings:
- [medium] 새 테마에서도 나 타일의 흑연 기본 색을 보존해야 한다 (crates/app/web/app.css:424)
  [확인] intent.md A4·결정 2와 plan.md 회귀 방지 대상은 나 타일의 기존 --rail-2(#27272A) 보존을 요구한다. 그러나 paper는 이 줄에서 --rail-2를 #332B23으로 덮어쓰며 slate(480줄)는 #24334C, sage(536줄)는 #1F352C로 바꾼다. .tile-shape.me-tile(1221줄)과 .swatch.rail-2가 이 변수를 사용하므로 색 설정을 바꾸지 않아도 테마 전환으로 기본 타일·흑연 견본의 색이 달라진다. E5는 기본 선언 문자열 존재만 확인하고 token_contrast는 대비만 확인하므로 이 명세 위반 상태에서도 통과한다. 실제 브라우저 표시는 재검증하지 않았다.
  Recommendation: paper·slate·sage에서 나 타일용 --rail-2를 기존 흑연 #27272A로 유지하고 필요한 테마 장식 색은 별도 토큰으로 분리한다. E5에 테마별 최종 --rail-2 및 기본 나 타일의 적용값 검증을 추가한다.

Next steps:
- 세 테마의 흑연 기본 색을 복구하고 E5를 테마별 적용값 검사로 보강한다.
- 수정 후 5종 기본 나 타일·색 견본과 E1~E8을 검증한다.
```

<details>
<summary>Raw JSON (라운드 1/2)</summary>

```json
{"verdict":"needs-attention","summary":"라운드 1/2: A4·결정 2의 흑연 기본 색 보존을 위반하며 E5가 이를 놓친다. 고정 범위 정적 검토 결과이며 빌드·테스트·실 화면은 재실행하지 않았다.","findings":[{"severity":"medium","title":"새 테마에서도 나 타일의 흑연 기본 색을 보존해야 한다","body":"[확인] intent.md A4·결정 2와 plan.md 회귀 방지 대상은 나 타일의 기존 --rail-2(#27272A) 보존을 요구한다. 그러나 paper는 이 줄에서 --rail-2를 #332B23으로 덮어쓰며 slate(480줄)는 #24334C, sage(536줄)는 #1F352C로 바꾼다. .tile-shape.me-tile(1221줄)과 .swatch.rail-2가 이 변수를 사용하므로 색 설정을 바꾸지 않아도 테마 전환으로 기본 타일·흑연 견본의 색이 달라진다. E5는 기본 선언 문자열 존재만 확인하고 token_contrast는 대비만 확인하므로 이 명세 위반 상태에서도 통과한다. 실제 브라우저 표시는 재검증하지 않았다.","file":"crates/app/web/app.css","line_start":424,"line_end":424,"confidence":0.98,"recommendation":"paper·slate·sage에서 나 타일용 --rail-2를 기존 흑연 #27272A로 유지하고 필요한 테마 장식 색은 별도 토큰으로 분리한다. E5에 테마별 최종 --rail-2 및 기본 나 타일의 적용값 검증을 추가한다."}],"next_steps":["세 테마의 흑연 기본 색을 복구하고 E5를 테마별 적용값 검사로 보강한다.","수정 후 5종 기본 나 타일·색 견본과 E1~E8을 검증한다."]}
```

</details>

### 라운드 1/2 판정 및 조치
| 지적 | 판정 | 조치 |
|---|---|---|
| `app.css:424,480,536` `paper` · `slate` · `sage`가 `--rail-2`를 흑연(`#27272A`)이 아닌 값으로 덮어씀 + E5 미검출 | 사실 | `view.test.mjs` 회귀 테스트 추가(RED 확인) → `--paper-rail-2` · `--slate-rail-2` · `--sage-rail-2` 를 `#27272A` 로 복구 → `plan.md` E5 CHECK 에 3종 테마 `--*-rail-2: #27272A;` 검증 보강(GREEN 확인) |

## 적대적 평가 라운드 2/2

- 리뷰어: Codex (`gpt-6.1-sol` · `effort: high` · Orca dispatch `ctx_99820cb7bdcd`, 외부 worktree `C:/Users/tskim/.claude/skills`, read-only 확인 완료)
- 범위: `93e8559..d138515`

### Codex Adversarial Review

```text
# Codex Adversarial Review

Target: branch diff against 93e8559
Verdict: approve

라운드 2/2: 고정 범위 93e8559..d138515에서 출하를 막을 추가 실질 결함은 확인하지 못했다. 라운드 1의 흑연 기본 색 위반은 해소됐으며, A1~A4·결정 1~4·E1~E8을 구현과 대조했다. 읽기 전용 정적 검토이며 제공된 테스트·브라우저 증거는 재실행하지 않았다.

No material findings.

Next steps:
- 조정자가 d138515 이후 최종 산출 revision으로 check_gates.py 전체를 재측정하고 eval.md 측정 커밋을 갱신한다.
- E8의 기존 실 화면 기록과 이번 흑연 색 수정 후 확인을 구분해 최종 증거를 남긴다. 라운드 2/2 검토는 여기서 종료한다.
```

<details>
<summary>Raw JSON (라운드 2/2)</summary>

```json
{"verdict":"approve","summary":"라운드 2/2: 고정 범위 93e8559..d138515에서 출하를 막을 추가 실질 결함은 확인하지 못했다. 라운드 1의 흑연 기본 색 위반은 해소됐으며, A1~A4·결정 1~4·E1~E8을 구현과 대조했다. 읽기 전용 정적 검토이며 제공된 테스트·브라우저 증거는 재실행하지 않았다.","findings":[],"next_steps":["조정자가 d138515 이후 최종 산출 revision으로 check_gates.py 전체를 재측정하고 eval.md 측정 커밋을 갱신한다.","E8의 기존 실 화면 기록과 이번 흑연 색 수정 후 확인을 구분해 최종 증거를 남긴다. 라운드 2/2 검토는 여기서 종료한다."]}
```

</details>

## 미조치 지적

없음
