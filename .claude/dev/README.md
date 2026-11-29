# The ~/dev files

`~/dev` is not a repo, so its two files live here too:

- `CLAUDE.md` goes to `~/dev/CLAUDE.md`.
- `skills/workflow/SKILL.md` goes to `~/dev/.claude/skills/workflow/SKILL.md`. It is the `/workflow` skill.

To put them back on a new computer, run from `~/dev`:
`mkdir -p .claude/skills/workflow && cp wiki/.claude/dev/CLAUDE.md . && cp wiki/.claude/dev/skills/workflow/SKILL.md .claude/skills/workflow/`.
If you change a file in `~/dev`, copy it here too, and commit it in a pull request.
