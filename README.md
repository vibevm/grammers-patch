# grammers-patch

The vibevm patch set over [grammers](https://codeberg.org/Lonami/grammers),
the Rust MTProto client library. It is a codkit
patch set of the `generic` type and a vibevm project.

Three locations take part, and none of them is inferred from another:

| Location | What it holds |
| --- | --- |
| this repository | the pin, the delta (patches and own code) and its history |
| the fork tree, `../grammers` by convention | upstream grammers at the pin with the delta applied, on `codkit/applied/<tag>` |
| the codkit installation | the tool itself |

## Why the patch set exists

grammers 0.12 hard-codes the RSA public keys of Telegram's servers. Our own
messenger backend serves the same protocol with its own key pair, so the
client must be able to receive the server keys it trusts. The patch adds an
optional key list to the connection parameters; when it is absent, grammers
behaves exactly as upstream. The design is recorded as DEC-001 in the
messenger backend.

The delta stays small and every hunk sits inside a codkit marker, so we move
to a newer grammers release when it suits us: `codkit cycle` to the new tag,
resolve, `save`.

## Everyday loop

```sh
export CODKIT_PATCHES_DIR=/path/to/grammers-patch CODKIT_FORK_DIR=/path/to/grammers
codkit load      # fork tree at the pin with the delta applied
# edit in the fork tree, run cargo test there
codkit status    # what is not in the patch set yet
codkit save      # extract it into delta/
codkit verify
```

The upstream remote of the fork tree is Codeberg. Own code lives only in this
repository, under `delta/own/`. The fork repository's `master` equals upstream
`master`; releases reach it only through `codkit publish`, and the working
branch `codkit/applied/<tag>` is never pushed. Consumers use the fork through
`[patch.crates-io]`, by path for local work or by the git revision of a
release.

## Mirrors

`mirrors.json` lists the GitHub and GitVerse mirrors of both repositories.
`node scripts/sync-mirrors.mjs --check` checks that they answer;
`node scripts/sync-mirrors.mjs` pushes `main` of this repository and the
upstream `master` of the fork. `scripts/sync-upstream.sh` fetches every
upstream branch and tag and mirrors them into the fork repository, never
with force.

## Licence

The patch set, including the own code, is UPL-1.0; see `LICENSE.md`.
Upstream grammers files keep their own `MIT OR Apache-2.0` licence. Our
changes never go upstream. The codkit packages under
`vibevm/vibepacks/org.vibevm.codkit/` carry their own UPL-1.0 notice,
`LICENSE-CODKIT.md`.
