# Differences with a project reason

`drift.py` does not report a difference whose key is on a line here. Each
line gives the key that `drift.py` prints, then the reason and who decided.
Add a line only with a reason.

These differences have a project reason, and `drift.py` does not check
them:

- Ballad Falls uses `AGENTS.md`, keeps its docs in `docs/` and lands by PR,
  because a push to `main` deploys the site.
- `/verify` names each repo's own paths and pinned versions.
- Hub's `/plain-style` and `/verify` follow the wiki's writing guide.
- `/speed` (Broken Friends) and `/paint` (Ballad Falls) belong to one
  project each.
- Bent Fables copies a shared skill, with the same name, when it needs
  one. A shared skill that it does not have yet is not drift.
- The sections inside a skill differ by project. `drift.py --sections`
  lists them, but does not count them as drift.

## Keys

(none yet)
