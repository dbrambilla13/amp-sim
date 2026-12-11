# Automatic review and merge

The owner works from a phone and lets Claude merge. Two paths may merge into `main`, and no other:

1. **The Claude session that opened the pull request** (in use today). It follows its own pull
   request until CI is green. It reviews the whole diff and fixes real findings, including those
   from `/ship` or `/code-review`. It squash-merges when the conditions under "Merge" below hold,
   then deletes the branch. It stops and asks the owner in the cases under "When it stops".
2. **`.github/workflows/claude-review.yml`** (off until a key is added, see "Setup"). It runs every
   time CI finishes on a pull request and follows the steps below.

## What happens on a pull request

For an open, non-draft pull request from a branch of this repository, on the commit CI just
checked:

1. **Review.** Claude reads the whole diff against the base for bugs and for the rules in
   `AGENTS.md`, `docs/DESIGN.md` and `.claude/skills/steward/SKILL.md`.
2. **Fix.** Claude fixes real problems: its own findings, comments left by Claude (`/ship`,
   `/code-review`, or comments with the Claude Code footer) and a red CI. It runs the checks from
   the steward skill and pushes to the pull request's branch, with `Review-Round: auto` as the last
   line of the commit message. The push runs CI again, and that run brings the workflow back.
3. **Merge.** A separate step, not Claude, squash-merges. It does so only when all of these hold:
   - Claude found nothing left to fix;
   - CI is green on that same commit, and no check fails;
   - the branch has not moved since CI ran;
   - there is no open review thread and no "changes requested" review.

   Then it deletes the branch.

## When it stops and leaves the pull request to the owner

- A comment from a person is waiting for an answer.
- A fix would change a design decision (archetypes, shared controls, stages, licence, plugin
  formats), or Claude cannot fix the problem. It says why in a comment on the pull request.
- The pull request already has 3 automatic fix commits. It comments once and stops.
- The pull request is a draft: marking it ready for review runs CI again, and the review starts
  then.

## Setup

- The Claude GitHub App is installed on the repository. Claude pushes with its token, and that is
  what runs CI again; pushes made with `GITHUB_TOKEN` would not.
- One repository secret: `CLAUDE_CODE_OAUTH_TOKEN` (from `claude setup-token`) or
  `ANTHROPIC_API_KEY`. Without it the workflow skips.
- A `workflow_run` workflow always runs from the file on `main`, so changes to it take effect once
  they are merged.
- Settings › General › Pull Requests › "Automatically delete head branches" also deletes the branch
  after a merge done by hand.
