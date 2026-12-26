# PROP-001: The grammers patch set

Status: accepted by the owner, 2026-12-26.

## 1. Purpose

vibevm's Telegram client, Mythos, talks MTProto through grammers. We keep our
own changes to grammers as a codkit patch set here, over a fork tree of the
upstream, so that:

- each change is a reviewed, marked intervention, never an untracked edit of a
  vendored copy;
- we move to a newer grammers release when it suits us, not when upstream
  ships one.

Our changes never go upstream (owner ruling, 2026-12-26).

## 2. Locations

| Role | Path by convention | Remote |
| --- | --- | --- |
| patch set (this repository) | `/data/git/grammers-patch` | `vibevm/grammers-patch` on GitHub and GitVerse |
| fork tree | `/data/git/grammers` | `vibevm/grammers` on GitHub and GitVerse |
| upstream | — | `https://codeberg.org/Lonami/grammers` |

The fork tree's `upstream` remote is Codeberg. The GitHub repository
`Lonami/grammers` stopped at 0.8 in February 2026 and is not an upstream.

## 3. Pin

`v0.12.0` at `e61cf8585e1e9969ab81eda9fb4725a1500e2d86` ("Bump to v0.12.0",
2026-11-08), the commit every published 0.12.0 crate records in
`.cargo_vcs_info.json`. Upstream has no tag on it; the pin is the commit.

## 4. Scope rules

1. **Only what Mythos needs.** A patch exists because a vibevm surface or test
   needs it, and its marker reason says which.
2. **Upstream behaviour by default.** Every patch is opt-in at the API level.
   A consumer that does not use the new parameter gets upstream grammers
   exactly.
3. **Minimal intervention.** No reformatting, no deletions of upstream lines,
   no drive-by fixes; codkit's `minimal-intervention@1` discipline holds.
   Upstream files carry only thin marker hooks; the logic is own code.
4. **Licence.** `MIT OR Apache-2.0`, the licence of grammers itself. No GPL
   or AGPL code enters the delta.
5. **Never upstream.** No patch is shaped for upstream, offered upstream or
   sent as a pull request.
6. **Own code lives only in the patch set**, under `delta/own/`. The fork
   tree holds a materialized copy that git ignores; no branch of the fork
   repository carries it except a release made by `codkit publish`.
7. **The fork repository is upstream.** Its `master` equals upstream
   `master`, with no change to grammers code outside the patch set. Nothing
   but upstream history and `codkit publish` releases is ever pushed there.

## 5. Patch inventory

| Id | Crates | What | Why |
| --- | --- | --- | --- |
| CK-rsa-000..005 | `grammers-mtproto`, `grammers-mtsender` | own code `delta/own/rsa/` plus five marker hooks: optional server RSA public keys in the connection parameters; `None` keeps the built-in Telegram keys | our messenger backend uses its own key pair (messenger backend DEC-001) |

## 6. Consumers

A consumer uses the patched crates through `[patch.crates-io]`:

- local work: `path = "<fork tree>/<crate>"` for the six workspace crates;
- published: `git = "https://github.com/vibevm/grammers"` with the `rev` of
  a `codkit publish` release, recorded in the consumer's `Cargo.lock`.

## 7. Mirrors and publication

- `mirrors.json` names the GitHub and GitVerse remotes of both repositories.
  For the fork, `scripts/sync-mirrors.mjs` pushes only `master`, the upstream
  mirror.
- A release is made only by `codkit publish` from an immutable patch-set
  commit. It goes to its own release ref, so publication never rewrites a
  published branch. The release ref and its tag are then mirrored to GitVerse.
- The working branch `codkit/applied/<tag>` stays local and is never pushed.
- A push needs the owner's consent.
