use an_core::browse::{self, BrowseError, CHUNK, MAX_ENTRIES, MAX_FILE};
use std::fs;
use std::path::{Path, PathBuf};

/// 시험 폴더 — `work/`(에이전트 폴더)와 그 옆 `outside/`(밖).
fn setup(tag: &str) -> (PathBuf, PathBuf) {
    let base = std::env::temp_dir().join(format!("an-core-browse-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let work = base.join("work");
    let outside = base.join("outside");
    fs::create_dir_all(work.join("src/deep")).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(work.join("README.md"), "# hi\n").unwrap();
    fs::write(work.join("src/main.rs"), "fn main() {}\n").unwrap();
    fs::write(work.join("src/deep/a.txt"), "a").unwrap();
    fs::write(outside.join("secret.txt"), "outside").unwrap();
    (work, outside)
}

fn denied(r: Result<impl std::fmt::Debug, BrowseError>) -> bool {
    matches!(r, Err(BrowseError::Denied))
}

#[test]
fn path_inside_resolves() {
    let (work, _) = setup("inside");
    let p = browse::resolve(&work, "src/deep/a.txt").unwrap();
    assert_eq!(fs::read_to_string(p).unwrap(), "a");
    assert!(browse::resolve(&work, "").unwrap().is_dir());
}

/// 밖 · 형식이 틀린 경로 — 사유와 무관하게 모두 같은 `files_denied`.
#[test]
fn path_escape_denied_with_one_code() {
    let (work, _) = setup("escape");
    let abs = work.join("README.md").to_string_lossy().replace('\\', "/");
    let cases = [
        "..",
        "../outside/secret.txt",
        "src/../../outside/secret.txt",
        "src/./main.rs",
        "./README.md",
        "/README.md",
        "README.md/",
        "src//main.rs",
        "src\\main.rs",
        "C:/Windows/win.ini",
        "C:",
        "//server/share/x",
        "\\\\server\\share\\x",
        abs.as_str(),
        "README.md.",
        "README.md ",
        "readme.md",
        "README.md:stream",
        "README.md::$DATA",
        "NUL",
        "CON",
        "src/nul",
        "README~1.MD",
        "no_such_file",
        "src/main.rs/x",
        "a\u{0}b",
    ];
    let mut wrong = Vec::new();
    for rel in cases {
        let r = browse::resolve(&work, rel);
        if !denied(r) {
            wrong.push(rel);
        }
        let code = browse::list(&work, rel).err().map(|e| e.code());
        if code != Some("files_denied") {
            wrong.push(rel);
        }
    }
    println!("targets={} violations={}", cases.len(), wrong.len());
    assert!(wrong.is_empty(), "거절되지 않음: {wrong:?}");
}

/// `.git` · 비밀 의심 이름 — 목록에서 빠지고 경로로 부르면 거절.
#[test]
fn hidden_names_listed_out_and_denied() {
    let (work, _) = setup("hidden");
    let names = [
        ".git", ".GIT", ".env", ".env.local", ".ENV.prod", "server.pem", "tls.KEY", "cert.pfx", "cert.p12", "id_rsa", "id_rsa.pub",
        "id_ed25519", "id_ed25519.pub", ".npmrc", ".pypirc", "credentials", "credentials.json", "secrets.yaml", "Secrets",
    ];
    for n in &names[2..] {
        fs::write(work.join(n), "x").unwrap();
    }
    fs::create_dir_all(work.join(".git/objects")).unwrap();
    fs::write(work.join(".git/config"), "x").unwrap();
    fs::write(work.join("src/.env"), "x").unwrap();
    let listed: Vec<String> = browse::list(&work, "").unwrap().entries.into_iter().map(|e| e.name).collect();
    let leaked: Vec<&str> = names.iter().copied().filter(|n| listed.iter().any(|l| l == n)).collect();
    assert!(leaked.is_empty(), "목록에 숨김 이름: {leaked:?}");
    let mut wrong = Vec::new();
    for n in names.iter().map(|n| n.to_string()).chain([".git/config".into(), "src/.env".into(), ".git/objects".into()]) {
        if !denied(browse::read_chunk(&work, &n, 0, None)) {
            wrong.push(n);
        }
    }
    println!("targets={} violations={}", names.len() + 3, wrong.len());
    assert!(wrong.is_empty(), "거절되지 않음: {wrong:?}");
    for ok in ["environment.md", "keys.md", "my.env.txt", "monkey.rs"] {
        assert!(!browse::hidden(ok), "{ok} 는 숨김이 아니다");
    }
}

/// junction(Windows — 권한 상승 불필요) 경유는 거절, 목록에서 빠진다.
#[cfg(windows)]
#[test]
fn junction_denied_and_listed_out() {
    let (work, outside) = setup("junction");
    let link = work.join("jump");
    let st = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(&link)
        .arg(&outside)
        .output()
        .unwrap();
    assert!(st.status.success(), "mklink /J 실패: {st:?}");
    assert!(link.join("secret.txt").is_file(), "junction 이 밖을 가리킨다");
    assert!(denied(browse::resolve(&work, "jump")));
    assert!(denied(browse::resolve(&work, "jump/secret.txt")));
    assert!(denied(browse::read_chunk(&work, "jump/secret.txt", 0, None)));
    assert!(denied(browse::list(&work, "jump")));
    let listed = browse::list(&work, "").unwrap().entries;
    assert!(!listed.iter().any(|e| e.name == "jump"), "junction 이 목록에: {listed:?}");
    // 폴더 안을 가리키는 junction 도 링크라서 거절 — 정규화 비교가 아니라 링크 검사가 막는다.
    let inner = work.join("inner");
    let st = std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(&inner).arg(work.join("src")).output().unwrap();
    assert!(st.status.success());
    assert!(denied(browse::read_chunk(&work, "inner/main.rs", 0, None)));
    let _ = fs::remove_dir(&link);
    let _ = fs::remove_dir(&inner);
}

/// symlink — 권한이 없으면(개발자 모드 꺼짐) 만들 수 없어 그 경우만 건너뛴다.
#[test]
fn symlink_denied_when_creatable() {
    let (work, outside) = setup("symlink");
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(outside.join("secret.txt"), work.join("ln.txt")).is_ok();
    #[cfg(not(windows))]
    let made = std::os::unix::fs::symlink(outside.join("secret.txt"), work.join("ln.txt")).is_ok();
    if !made {
        println!("symlink 만들기 권한 없음 — 건너뜀");
        return;
    }
    assert!(denied(browse::read_chunk(&work, "ln.txt", 0, None)));
    assert!(!browse::list(&work, "").unwrap().entries.iter().any(|e| e.name == "ln.txt"));
}

/// 폴더를 쓸 수 없으면(없음 · 파일) `files_off`.
#[test]
fn path_bad_folder_is_off() {
    let (work, _) = setup("off");
    let r = browse::list(&work.join("nope"), "");
    assert_eq!(r.err().map(|e| e.code()), Some("files_off"));
    let r = browse::list(&work.join("README.md"), "");
    assert_eq!(r.err().map(|e| e.code()), Some("files_off"));
}

#[test]
fn list_dirs_first_then_name_case_insensitive() {
    let (work, _) = setup("order");
    fs::write(work.join("b.txt"), "").unwrap();
    fs::write(work.join("A.txt"), "12345").unwrap();
    fs::create_dir(work.join("zeta")).unwrap();
    fs::create_dir(work.join("Alpha")).unwrap();
    let l = browse::list(&work, "").unwrap();
    let names: Vec<&str> = l.entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["Alpha", "src", "zeta", "A.txt", "b.txt", "README.md"]);
    assert!(!l.more);
    let a = l.entries.iter().find(|e| e.name == "A.txt").unwrap();
    assert_eq!((a.dir, a.size), (false, 5));
    assert_eq!(browse::list(&work, "src").unwrap().entries[0].name, "deep");
}

/// 1,000 개 경계 — 정확히 1,000 이면 다 보이고 `more` 거짓, 1,001 이면 1,000 + `more`.
#[test]
fn list_caps_at_max_entries() {
    let (work, _) = setup("cap");
    let d = work.join("many");
    fs::create_dir(&d).unwrap();
    for i in 0..MAX_ENTRIES - 1 {
        fs::write(d.join(format!("f{i:04}.txt")), "").unwrap();
    }
    let l = browse::list(&work, "many").unwrap();
    assert_eq!((l.entries.len(), l.more), (MAX_ENTRIES - 1, false));
    fs::write(d.join("x1.txt"), "").unwrap();
    let l = browse::list(&work, "many").unwrap();
    assert_eq!((l.entries.len(), l.more), (MAX_ENTRIES, false));
    fs::write(d.join("x2.txt"), "").unwrap();
    let l = browse::list(&work, "many").unwrap();
    assert_eq!((l.entries.len(), l.more), (MAX_ENTRIES, true));
}

fn write_len(p: &Path, n: u64) {
    fs::write(p, vec![b'x'; n as usize]).unwrap();
}

#[test]
fn read_chunks_cover_file() {
    let (work, _) = setup("chunks");
    let n = (CHUNK * 2 + 7) as u64;
    write_len(&work.join("big.txt"), n);
    let c0 = browse::read_chunk(&work, "big.txt", 0, None).unwrap();
    assert_eq!((c0.size, c0.offset, c0.data.len()), (n, 0, CHUNK));
    let c1 = browse::read_chunk(&work, "big.txt", CHUNK as u64, Some((c0.size, c0.mtime))).unwrap();
    assert_eq!(c1.data.len(), CHUNK);
    let c2 = browse::read_chunk(&work, "big.txt", 2 * CHUNK as u64, Some((c0.size, c0.mtime))).unwrap();
    assert_eq!(c2.data.len(), 7);
    let empty = work.join("empty.txt");
    fs::write(&empty, "").unwrap();
    assert!(browse::read_chunk(&work, "empty.txt", 0, None).unwrap().data.is_empty());
    assert!(denied(browse::read_chunk(&work, "src", 0, None)), "폴더는 읽지 않는다");
}

/// 1 MiB 경계 — 정확히 MAX_FILE 은 읽고, +1 은 too_large.
#[test]
fn read_size_limit_boundary() {
    let (work, _) = setup("limit");
    write_len(&work.join("at.txt"), MAX_FILE);
    write_len(&work.join("over.txt"), MAX_FILE + 1);
    write_len(&work.join("under.txt"), MAX_FILE - 1);
    assert!(browse::read_chunk(&work, "at.txt", 0, None).is_ok());
    assert!(browse::read_chunk(&work, "under.txt", 0, None).is_ok());
    let e = browse::read_chunk(&work, "over.txt", 0, None).unwrap_err();
    assert_eq!(e.code(), "too_large");
    assert_eq!(browse::MAX_CHUNKS, 32);
}

/// 앞 조각 뒤 크기 · 수정 시각이 바뀌면 changed — 위치가 크기를 넘어도.
#[test]
fn read_change_between_chunks() {
    let (work, _) = setup("change");
    let p = work.join("f.txt");
    write_len(&p, CHUNK as u64 + 10);
    let c0 = browse::read_chunk(&work, "f.txt", 0, None).unwrap();
    write_len(&p, CHUNK as u64 + 11);
    let e = browse::read_chunk(&work, "f.txt", CHUNK as u64, Some((c0.size, c0.mtime))).unwrap_err();
    assert_eq!(e.code(), "changed");
    let e = browse::read_chunk(&work, "f.txt", 0, Some((c0.size + 1, c0.mtime + 1))).unwrap_err();
    assert_eq!(e.code(), "changed");
    let e = browse::read_chunk(&work, "f.txt", 10 * CHUNK as u64, None).unwrap_err();
    assert_eq!(e.code(), "changed");
}
