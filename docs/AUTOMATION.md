# Hourly review and merge

A Claude scheduled task runs every hour on the owner's account. It is the only automation allowed
to merge into `main`.

For each open, non-draft pull request it does three things:

1. **Review.** It reads the whole diff against `main` for bugs and for the rules in `AGENTS.md`,
   `docs/DESIGN.md` and `.claude/skills/steward/SKILL.md`.
2. **Fix.** It fixes real problems: its own findings, review threads left by Claude (`/ship`,
   `/code-review`, or comments with the Claude Code footer) and red CI. It runs the checks from the
   steward skill, pushes to the pull request's branch, replies on the threads and resolves them.
   A pull request it pushed to merges at a later run, after CI passes on the new commit.
3. **Merge.** It squash-merges only when all of these hold:
   - CI is green on the head commit and GitHub reports the branch mergeable;
   - its own review found nothing blocking;
   - there is no open review thread or "changes requested" review;
   - no comment from a person is waiting for an answer;
   - the change moves no design decision (archetypes, controls, stages, licence, plugin formats),
     unless the owner approved it on the pull request.

It leaves a pull request alone and notifies the owner instead when:
- a person's comment is waiting;
- a fix would change a design decision;
- the same pull request has needed fixes in 3 runs in a row.

When there are no open pull requests the run ends at once. The task is set up and paused from
the owner's scheduled tasks in Claude, not from this repository.
