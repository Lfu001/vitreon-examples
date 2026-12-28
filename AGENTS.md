# Vitreon examples

Keep each application in its own directory with a Cargo manifest, lockfile, toolchain and README. Test the directory in isolation. Add the directory to the CI example matrix and the root index. Use only the public Vitreon API. Run the format, Clippy and test commands in .github/workflows/ci.yml from the application directory before committing.

Write maintained files and commits in English. Use the user's language in conversation. Preserve unrelated edits and inspect the staged diff for each independent commit.

The coordinator pins scope, base and acceptance criteria. The implementer owns the PR against main, repairs and CI follow-up. An independent reviewer checks the exact candidate in a fresh context and records evidence against every criterion. The coordinator merges only when the current candidate includes main and has both independent approval and passing PR CI on that SHA. Repeat both checks after any change. Verify main CI after merging and pause further merges on failure.
