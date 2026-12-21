use std::borrow::Cow;

/// Formats a finished jj call as the result's text blocks. `notes` are the
/// server's own remarks, e.g. from [`decode`].
///
/// On success: stdout as is, then a second block with stderr and the notes if
/// there are any, so neither runs into the output. On failure: one block with
/// the `$ ` line, stdout, stderr, the notes, and an `exit code: N` line.
/// `exit_code` is `None` if jj was killed by a signal. Returns the blocks and
/// whether the call failed.
pub(super) fn format_output(
    argv: &[String],
    stdout: &str,
    stderr: &str,
    notes: &[String],
    exit_code: Option<i32>,
) -> (Vec<String>, bool) {
    let mut blocks = vec![];
    let mut out = if exit_code == Some(0) {
        blocks.push(stdout.to_owned());
        String::new()
    } else {
        command_line(argv)
    };
    let mut section = |text: &str| {
        if text.is_empty() {
            return;
        }
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(text);
    };
    if exit_code != Some(0) {
        section(stdout);
    }
    section(stderr);
    for note in notes {
        section(note);
    }
    if exit_code == Some(0) {
        if !out.is_empty() {
            blocks.push(out);
        }
        return (blocks, false);
    }
    if stdout.is_empty() && stderr.is_empty() {
        section("(no output)");
    }
    match exit_code {
        Some(code) => section(&format!("exit code: {code}")),
        None => section("exit code: none (killed by a signal)"),
    }
    blocks.push(out);
    (blocks, true)
}

/// Decodes jj's output as UTF-8. Invalid bytes are replaced, and a note says
/// so.
pub(super) fn decode<'a>(bytes: &'a [u8], stream: &str) -> (Cow<'a, str>, Option<String>) {
    let text = String::from_utf8_lossy(bytes);
    let note = matches!(text, Cow::Owned(_))
        .then(|| format!("({stream} was not valid UTF-8: invalid bytes are shown as U+FFFD)"));
    (text, note)
}

/// The `$ jj …` line that starts an error.
pub(super) fn command_line(argv: &[String]) -> String {
    format!("$ {}", command(argv))
}

/// The `jj …` command run, with each arg shell-quoted. Sent in every result's
/// `_meta`, and after `$ ` at the start of an error.
pub(super) fn command(argv: &[String]) -> String {
    let mut line = "jj".to_owned();
    for arg in argv {
        line.push(' ');
        line.push_str(&quote(arg));
    }
    line
}

/// Shell-quotes `arg` only if it needs it. Unlike `shlex`, this leaves `=`
/// alone, so flags print as `--revision=main` rather than `'--revision=main'`.
/// A leading `=` is still quoted, because zsh expands `=word`.
fn quote(arg: &str) -> Cow<'_, str> {
    let safe = |c: char| c.is_ascii_alphanumeric() || "_-./=:@,+%".contains(c);
    if !arg.is_empty() && !arg.starts_with('=') && arg.chars().all(safe) {
        Cow::Borrowed(arg)
    } else {
        Cow::Owned(format!("'{}'", arg.replace('\'', r"'\''")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(args: &[&str]) -> Vec<String> {
        args.iter().map(|arg| (*arg).to_owned()).collect()
    }

    #[test]
    fn quote_leaves_safe_args_alone() {
        assert_eq!(quote("--revision=main"), "--revision=main");
        assert_eq!(quote("main@origin"), "main@origin");
        assert_eq!(quote("src/a-b_c.rs"), "src/a-b_c.rs");
    }

    #[test]
    fn quote_wraps_unsafe_args() {
        assert_eq!(quote("trunk()..@"), "'trunk()..@'");
        assert_eq!(quote("a b"), "'a b'");
        assert_eq!(quote("it's"), r"'it'\''s'");
        assert_eq!(quote(""), "''");
        assert_eq!(quote("=eq"), "'=eq'");
    }

    #[test]
    fn decode_notes_invalid_utf8() {
        let (text, note) = decode(b"ok\n", "stdout");
        assert_eq!((text.as_ref(), note), ("ok\n", None));
        let (text, note) = decode(b"a\xffb", "stdout");
        assert_eq!(text, "a\u{fffd}b");
        assert_eq!(
            note.as_deref(),
            Some("(stdout was not valid UTF-8: invalid bytes are shown as U+FFFD)")
        );
    }

    #[test]
    fn command_quotes_args() {
        let argv = argv(&["log", "-r=a b"]);
        assert_eq!(command(&argv), "jj log '-r=a b'");
        assert_eq!(command_line(&argv), "$ jj log '-r=a b'");
    }

    #[test]
    fn output_success_is_stdout() {
        let (blocks, is_error) = format_output(&argv(&["log"]), "out\n", "", &[], Some(0));
        assert_eq!(blocks, ["out\n"]);
        assert!(!is_error);
    }

    #[test]
    fn output_success_puts_stderr_in_a_second_block() {
        let (blocks, is_error) =
            format_output(&argv(&["log"]), "out", "Warning: w\n", &[], Some(0));
        assert_eq!(blocks, ["out", "Warning: w\n"]);
        assert!(!is_error);
    }

    #[test]
    fn output_success_empty() {
        let (blocks, is_error) = format_output(&argv(&["status"]), "", "", &[], Some(0));
        assert_eq!(blocks, [""]);
        assert!(!is_error);
    }

    #[test]
    fn output_success_puts_notes_with_stderr() {
        let note = ["(stdout was not valid UTF-8)".to_owned()];
        let (blocks, _) = format_output(&argv(&["log"]), "a\u{fffd}", "", &note, Some(0));
        assert_eq!(blocks, ["a\u{fffd}", "(stdout was not valid UTF-8)"]);
        let (blocks, _) =
            format_output(&argv(&["log"]), "a\u{fffd}", "Warning: w\n", &note, Some(0));
        assert_eq!(
            blocks,
            ["a\u{fffd}", "Warning: w\n(stdout was not valid UTF-8)"]
        );
    }

    #[test]
    fn output_failure_includes_notes() {
        let note = ["(stderr was not valid UTF-8)".to_owned()];
        let (blocks, _) = format_output(&argv(&["log"]), "", "Error: \u{fffd}", &note, Some(1));
        assert_eq!(
            blocks,
            ["$ jj log\nError: \u{fffd}\n(stderr was not valid UTF-8)\nexit code: 1"]
        );
    }

    #[test]
    fn output_failure() {
        let (blocks, is_error) = format_output(&argv(&["log"]), "", "Error: bad\n", &[], Some(1));
        assert_eq!(blocks, ["$ jj log\nError: bad\nexit code: 1"]);
        assert!(is_error);

        let (blocks, _) = format_output(&argv(&["log"]), "out", "err", &[], Some(2));
        assert_eq!(blocks, ["$ jj log\nout\nerr\nexit code: 2"]);

        let (blocks, is_error) = format_output(&argv(&["log"]), "", "", &[], None);
        assert_eq!(
            blocks,
            ["$ jj log\n(no output)\nexit code: none (killed by a signal)"]
        );
        assert!(is_error);
    }
}
