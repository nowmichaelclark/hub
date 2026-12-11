# The ~/dev files

`~/dev` is not a repo, so its files live only here. `~/dev` links to them:

- `~/dev/CLAUDE.md` is a link to `hub/.claude/dev/CLAUDE.md`.
- `~/dev/.claude/skills/workflow` is a link to `hub/.claude/dev/skills/workflow`. It is the `/workflow` skill.
- `~/dev/tools` is a link to `hub/.claude/dev/tools`. It holds the tools that work across the projects (`tools/README.md`).
- `hub/.claude/dev/shared/` holds the standard copy of each shared piece (its `README.md`). It has no link: `~/dev/tools/drift.py` reads it from the hub.
- `~/dev/update-repos.sh` is a link to `hub/.claude/dev/update-repos.sh`. It clones or updates the four repos.

An edit in `~/dev` changes the file here, in the hub clone. Commit it in a pull request. The skill that `~/dev` sees is the one on the branch that `~/dev/hub` has checked out, so keep that clone on `main`.

To make the links on a new computer, clone the hub into `~/dev/hub`, then run from `~/dev`:
`mkdir -p .claude/skills && ln -s hub/.claude/dev/CLAUDE.md CLAUDE.md && ln -s ../../hub/.claude/dev/skills/workflow .claude/skills/workflow && ln -s hub/.claude/dev/tools tools && ln -s hub/.claude/dev/update-repos.sh update-repos.sh`. Then `./update-repos.sh` gets the other repos.
