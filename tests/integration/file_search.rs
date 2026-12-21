use rmcp::serde_json::json;

use crate::common::{Server, assert_snap, jj};

#[tokio::test]
async fn file_search() {
    let server = Server::spawn().await;
    let args = json!({"revision": "main", "pattern": "Tera", "paths": ["src"]});
    assert_snap!(server.ok("jj_file_search", args).await);
}

#[tokio::test]
async fn file_search_name_only() {
    let server = Server::spawn().await;
    let args = json!({
        "revision": "main",
        "pattern": "TERA",
        "kind": "substring",
        "ignore_case": true,
        "name_only": true,
    });
    assert_snap!(server.ok("jj_file_search", args).await);
}

/// A colon in the pattern isn't read as a pattern kind.
#[tokio::test]
async fn file_search_pattern_with_colon() {
    let server = Server::spawn().await;
    let args = json!({"revision": "main", "pattern": "tera::Result", "paths": ["src"]});
    assert_snap!(server.ok("jj_file_search", args).await);
}

/// A matching binary file is reported by name, not printed.
#[tokio::test]
async fn file_search_binary() {
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    jj(dir, &["git", "init"]);
    std::fs::write(dir.join("a.txt"), "needle\n").unwrap();
    std::fs::write(dir.join("b.bin"), b"\0needle\xff\n").unwrap();
    jj(dir, &["commit", "--message=files"]);

    let server = Server::spawn_in(dir).await;
    let args = json!({"revision": "@-", "pattern": "needle"});
    assert_eq!(
        server.ok("jj_file_search", args).await,
        "$ jj file search --ignore-working-copy --revision=@- --pattern=regex:needle \
         --line-number\n\
         a.txt:1:needle\n\
         Binary file matches: b.bin\n"
    );
    let args = json!({"revision": "@-", "pattern": "needle", "name_only": true});
    assert_eq!(
        server.ok("jj_file_search", args).await,
        "$ jj file search --ignore-working-copy --revision=@- --pattern=regex:needle \
         --name-only\n\
         a.txt\n\
         b.bin\n"
    );
}
