# PROP-001: The grammers patch set

Status: accepted by the owner, 2026-12-26.

## 1. Purpose

vibevm's Telegram client, Mythos, talks MTProto through grammers. We keep our
own changes to grammers as a codkit patch set here, over a fork tree of the
upstream, so that:

- each change is a reviewed, marked intervention, never an untracked edit of a
  vendored copy;
- we move to a newer grammers release when it suits us, not when upstream
  ships one;
- every hunk can go upstream unchanged if the owner decides to offer it.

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
4. **Licence.** `MIT OR Apache-2.0`, the upstream licence. No GPL or AGPL
   code enters the delta.
5. **No upstream PR without the owner.** Offering a patch upstream is the
   owner's decision, taken per patch.

## 5. Patch inventory

| Id | Crates | What | Why |
| --- | --- | --- | --- |
| CK-RSA-001 | `grammers-mtproto`, `grammers-mtsender` | optional server RSA public keys in the connection parameters; `None` keeps the built-in Telegram keys | our messenger backend uses its own key pair (messenger backend DEC-001) |

## 6. Consumers

A consumer uses the patched crates through `[patch.crates-io]`:

- local work: `path = "<fork tree>/grammers-mtproto"` and the same for
  `grammers-mtsender`;
- published: `git = "https://github.com/vibevm/grammers"` with the `rev` of
  `codkit/applied/v0.12.0`, recorded in the consumer's `Cargo.lock`.

## 7. Mirrors and publication

`mirrors.json` names the GitHub and GitVerse remotes of both repositories;
`scripts/sync-mirrors.mjs` checks or pushes them. A push needs the owner's
consent each time. Each pin has its own `codkit/applied/<tag>` branch, so a
new pin never rewrites a published branch.
