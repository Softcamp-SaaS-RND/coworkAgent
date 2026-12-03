# Windows — 리포 경로에 한글이 있으면 앱 빌드 실패(RC.EXE)

> 환경 함정 노트. Orca worktree 처럼 리포 폴더 이름에 한글이 있을 때 읽는다.

## 증상

`coworkagent-app` 빌드 스크립트가 실패한다(2026-12-03, 개발 PC 실측 — 폴더 `D:\dev\git\orca-worktree\Agent아이콘-추가`):

```text
리소스 컴파일: Failed("RC.EXE failed to compile specified resource file")
```

`CARGO_TARGET_DIR` 를 영문 경로로 옮겨도 같다.

## 원인

`crates/app/build.rs` 가 만드는 rc 파일이 실행 파일 아이콘을 리포 안 절대 경로(`CARGO_MANIFEST_DIR/assets/coworkAgent.ico`)로 가리키고, RC.EXE 가 그 경로의 한글을 읽지 못한다 [추론 — 영문 드라이브로 옮기면 통과].

## 우회

영문 드라이브 이름을 붙여 그 아래에서 cargo 를 돌린다(같은 폴더라 파일은 하나).

```powershell
subst W: "D:\dev\git\orca-worktree\<한글 폴더>"
Set-Location W:cargo test --workspace
```

`check_gates.py` 는 Task 폴더를 실제 경로로 풀어 `W:\` 에서는 돌지 않는다 — 리포 경로에서 돌리되 CHECK 의 작업 폴더만 `W:\` 로 바꾸는 래퍼를 쓴다.
