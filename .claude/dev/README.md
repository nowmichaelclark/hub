# The ~/dev files

`~/dev` is not a repo, so its two files live only here. `~/dev` links to them:

- `~/dev/CLAUDE.md` is a link to `wiki/.claude/dev/CLAUDE.md`.
- `~/dev/.claude/skills/workflow` is a link to `wiki/.claude/dev/skills/workflow`. It is the `/workflow` skill.

An edit in `~/dev` changes the file here, in the wiki clone. Commit it in a pull request. The skill that `~/dev` sees is the one on the branch that `~/dev/wiki` has checked out, so keep that clone on `main`.

To make the links on a new computer, run from `~/dev`:
`mkdir -p .claude/skills && ln -s wiki/.claude/dev/CLAUDE.md CLAUDE.md && ln -s ../../wiki/.claude/dev/skills/workflow .claude/skills/workflow`.
