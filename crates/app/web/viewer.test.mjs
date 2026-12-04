// node --test crates/app/web/ — 에이전트 폴더 보기 화면 로직(js/logic/viewer.js). DOM 없음.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  CODE_LANGS,
  FILES_FAIL,
  MAX_VIEWERS,
  closeViewer,
  fenceLang,
  filesText,
  joinPath,
  leaveViewers,
  openViewer,
  pinViewer,
  raiseViewer,
  screenKey,
  stackOrder,
  topViewer,
  viewKind,
  viewerKey,
} from "./js/logic/viewer.js";

/// highlight.js common 묶음(11.11.1)이 아는 언어 — 확장자 표는 이 안의 이름만.
const BUNDLED = "bash c cpp csharp css diff go graphql ini java javascript json kotlin less lua makefile markdown objectivec perl php php-template plaintext python python-repl r ruby rust scss shell sql swift typescript vbnet wasm xml yaml".split(" ");

test("확장자별 보기 — markdown · html · 소스 하이라이트 · 그 밖 원문", () => {
  assert.deepEqual(viewKind("README.md"), { kind: "markdown", rawLang: "markdown" });
  assert.deepEqual(viewKind("docs/guide.MARKDOWN"), { kind: "markdown", rawLang: "markdown" });
  assert.deepEqual(viewKind("index.html"), { kind: "html", rawLang: "xml" });
  assert.deepEqual(viewKind("a/b/page.HTM"), { kind: "html", rawLang: "xml" });
  assert.deepEqual(viewKind("src/main.rs"), { kind: "code", lang: "rust" });
  assert.deepEqual(viewKind("app.test.mjs"), { kind: "code", lang: "javascript" });
  assert.deepEqual(viewKind("x.tsx"), { kind: "code", lang: "typescript" });
  assert.deepEqual(viewKind("Cargo.toml"), { kind: "code", lang: "ini" });
  assert.deepEqual(viewKind("Makefile"), { kind: "code", lang: "makefile" });
  for (const t of ["x.constructor", "x.toString", "x.__proto__", "notes.txt", "run.log", "LICENSE", ".gitignore", "a.", "x.unknown", "script.ps1", "run.bat"]) assert.deepEqual(viewKind(t), { kind: "text" }, t);
  const off = Object.entries(CODE_LANGS).filter(([, l]) => !BUNDLED.includes(l));
  assert.deepEqual(off, [], "묶음에 없는 언어");
});

test("코드 블록 언어 표시 — 확장자 · 언어 이름, 모르면 null", () => {
  assert.equal(fenceLang("rust"), "rust");
  assert.equal(fenceLang("rs"), "rust");
  assert.equal(fenceLang(" TS "), "typescript");
  assert.equal(fenceLang("sh"), "bash");
  assert.equal(fenceLang("html"), "xml");
  assert.equal(fenceLang(""), null);
  assert.equal(fenceLang("brainfuck"), null);
  for (const p of ["constructor", "toString", "valueOf", "__proto__", "hasOwnProperty"]) assert.equal(fenceLang(p), null, p);
});

test("경로 잇기 · 팝업 열쇠 · 문구", () => {
  assert.equal(joinPath("", "src"), "src");
  assert.equal(joinPath("src", "main.rs"), "src/main.rs");
  assert.equal(viewerKey(3, "src/main.rs"), "3:src/main.rs");
  assert.equal(filesText("files_off"), "상대가 이 에이전트의 폴더 보기를 허용하지 않았습니다");
  assert.equal(filesText("old_peer"), "상대 앱이 이 기능을 모르는 버전입니다");
  assert.equal(filesText("binary"), "미리 볼 수 없는 파일입니다(텍스트 · 1 MiB 이하만)");
  assert.equal(filesText("changed"), "파일이 바뀌었습니다 — 다시 열기");
  assert.equal(filesText("retry"), FILES_FAIL);
  assert.equal(filesText(undefined), FILES_FAIL);
  for (const p of ["constructor", "toString", "__proto__"]) assert.equal(filesText(p), FILES_FAIL, p);
});

/// 열기 n 번 — 목록 · 마지막 결과.
function openMany(keys, list = [], seq = 1) {
  let r;
  for (const k of keys) {
    r = openViewer(list, k, seq++);
    list = r.list;
  }
  return { list, r, seq };
}

test("팝업 여러 개 · ESC 는 맨 위만 · × 는 그것만", () => {
  let { list } = openMany(["a", "b", "c"]);
  assert.deepEqual(stackOrder(list), ["a", "b", "c"]);
  assert.equal(topViewer(list), "c");
  list = closeViewer(list, topViewer(list));
  assert.deepEqual(stackOrder(list), ["a", "b"]);
  list = closeViewer(list, "a");
  assert.deepEqual(stackOrder(list), ["b"]);
  assert.equal(topViewer(closeViewer(list, "b")), null);
});

test("같은 파일 다시 열기 = 맨 위로(새 팝업 없음) · 누르면 맨 위로", () => {
  let { list, seq } = openMany(["a", "b", "c"]);
  const r = openViewer(list, "a", seq++);
  assert.equal(r.raised, "a");
  assert.equal(r.list.length, 3);
  assert.deepEqual(stackOrder(r.list), ["b", "c", "a"]);
  list = raiseViewer(r.list, "b", seq++);
  assert.equal(topViewer(list), "b");
});

test("핀 — 핀 없는 것보다 늘 위, 핀 없는 것을 올려도 핀 아래", () => {
  let { list, seq } = openMany(["a", "b", "c"]);
  list = pinViewer(list, "a", true);
  assert.deepEqual(stackOrder(list), ["b", "c", "a"]);
  list = raiseViewer(list, "b", seq++);
  assert.deepEqual(stackOrder(list), ["c", "b", "a"], "핀 없는 것 안에서만 위로");
  list = pinViewer(list, "c", true);
  list = raiseViewer(list, "a", seq++);
  assert.deepEqual(stackOrder(list), ["b", "c", "a"], "핀 무리 안에서 최근 것이 위");
  assert.equal(topViewer(list), "a", "ESC 는 핀 팝업도 닫는다(맨 위)");
  list = pinViewer(list, "a", false);
  assert.deepEqual(stackOrder(list), ["b", "a", "c"], "핀을 빼면 핀 없는 무리로(최근 순서는 그대로)");
});

test("다른 대화 · 화면으로 가면 핀 없는 것만 닫힌다", () => {
  let { list } = openMany(["a", "b", "c"]);
  list = pinViewer(list, "b", true);
  assert.deepEqual(leaveViewers(list), ["a", "c"]);
  for (const k of leaveViewers(list)) list = closeViewer(list, k);
  assert.deepEqual(stackOrder(list), ["b"]);
});

test("상한 8 — 넘으면 가장 오래된 핀 없는 것을 닫고, 모두 핀이면 거절", () => {
  assert.equal(MAX_VIEWERS, 8);
  const keys = Array.from({ length: 8 }, (_, i) => `k${i}`);
  let { list, r, seq } = openMany(keys);
  assert.deepEqual(r.closed, [], "8 개까지는 닫지 않는다");
  assert.equal(list.length, 8);
  list = pinViewer(list, "k0", true);
  r = openViewer(list, "k8", seq++);
  assert.deepEqual(r.closed, ["k1"], "핀 k0 은 남고 가장 오래된 핀 없는 k1");
  assert.equal(r.list.length, 8);
  list = r.list;
  for (const k of stackOrder(list)) list = pinViewer(list, k, true);
  r = openViewer(list, "k9", seq++);
  assert.equal(r.refused, true);
  assert.equal(r.list, list, "거절이면 목록 그대로");
  assert.equal(openViewer(list, "k0", seq++).refused, false, "이미 연 것은 거절 없이 위로");
});

test("화면 열쇠 — 같은 대화의 글 고르기는 같은 화면", () => {
  assert.equal(screenKey("#c/3"), screenKey("#c/3/m/9"));
  assert.notEqual(screenKey("#c/3"), screenKey("#c/4"));
  assert.notEqual(screenKey("#c/3"), screenKey("#activity"));
  assert.notEqual(screenKey("#settings/agents"), screenKey("#settings/conn"));
});
