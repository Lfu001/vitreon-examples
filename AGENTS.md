# Vitreon examples

Keep each program runnable from a standalone checkout with the pinned Git dependency. Preserve the public API boundary. Update the command, expected output and integration test together. Run the checks in README.md before committing.

Write maintained files and commits in English. Use the user's language in conversation. Preserve unrelated edits and inspect the staged diff for each independent commit.

The coordinator pins scope, base and acceptance criteria. The implementer owns the PR against main, repairs and CI follow-up. An independent reviewer checks the exact candidate in a fresh context and records evidence against every criterion. The coordinator merges only when the current candidate includes main and has both independent approval and passing PR CI on that SHA. Repeat both checks after any change. Verify main CI after merging and pause further merges on failure.
