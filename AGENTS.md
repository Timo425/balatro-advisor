Read `CLAUDE.md` first for the project rules, including local data, private fixtures and cloud
sessions. Read `docs/workflow.md` directly for the required advice workflow, including step 5.
Codex must open both files even when the import below is shown as plain text.

For a fresh local author session without the Claude SessionStart hook, run
`bash tools/pull-fixtures.sh` in the main checkout. For a cloud author use `bash tools/cloud-setup.sh`.
Read-only reviewers use the supplied revisions and data paths without pulling or changing anything.
The step 5 reviewer and checker prompts are in `.claude/agents/`. The task-end review uses
`fan-out-review` §0, including its usage check. Follow the cloud handoff when T3 is unavailable.

@[docs/workflow.md](docs/workflow.md)
