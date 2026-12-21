Read-only access to the jj (Jujutsu) repo in this server's working directory. Use it to inspect any revision without checking it out.

Every jj call runs with --ignore-working-copy, so `@` is the working copy as of its last snapshot and may be stale. Prefer change IDs, bookmarks or other revsets to `@`.

Arguments:
- `revset`: a jj revset (jj_help topic `revsets`).
- `revision`: a revset that must match a single change.
- `paths`: fileset expressions (jj_help topic `filesets`). Plain paths work, but a path with special characters such as `(`, `)`, `~`, `&`, `|` or spaces must be double-quoted inside the string, e.g. `"app/(auth)/page.tsx"`.
- `template`: a jj template (jj_help topic `templates`).

A successful result is just jj's output. Anything jj prints to stderr, such as warnings, is sent separately, so it never mixes into the output. If jj fails, the result is an error: the exact command run (`$ jj ...`), jj's output, and `exit code: N`.

Suggested review flow, passing the change under review as `revset`/`revision`:
1. jj_show for its description and changed files.
2. jj_diff with `paths` to read the diff a file or directory at a time.
3. jj_file_show to read whole files at that revision for context.

Tips:
- To review a branch's own changes, use jj_diff_range with `from: "fork_point(trunk() | <branch>)"` and `to: "<branch>"`. `from: "trunk()"` also shows trunk's newer commits as reverted, and jj_diff `trunk()..<branch>` fails if the branch merged trunk.
- To see what changed between two versions of a whole branch (e.g. before and after a rebase), use jj_interdiff with `from` and `to` set to each version's commits, e.g. `"fork_point(trunk() | <old>)..<old>"`.
- For structured output, build JSON in `template`, e.g. `json({'id' => change_id.short(), 'desc' => description.first_line()}) ++ "\n"`. Other useful template features: `revset("...")` and `.contained_in("...")`, `with(value, |name| ...)`, `.normal_value().file_type()` and `.executable()` in jj_file_list, and `.hunk_index()` in jj_file_annotate.
