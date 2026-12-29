# Releasing this fork

Releases of this fork are GitHub Releases on `yurasmetanka/Verso`, and there
is no other server. Verso reads
`https://github.com/yurasmetanka/Verso/releases/latest/download/latest.json`,
its signature and the archives beside it. GitHub builds the draft; the
signature is made on your Mac, and the secret key never leaves it.

## Once: GitHub Actions

GitHub doesn't run a fork's workflows until you allow it. Open the
[Actions tab](https://github.com/yurasmetanka/Verso/actions) and press the
button that enables them. A push to `master` should then start a CI run. If a
tag was pushed before that, start the build by hand:
`gh workflow run release.yml --repo yurasmetanka/Verso -f tag=v<version>`.

## Once: the signing key

```sh
brew install minisign
minisign -G -E -p crates/verso-update/keys/fork.pub -s ~/.minisign/verso-fork.key
```

Choose a password, and keep a copy of `~/.minisign/verso-fork.key` somewhere
safe. Commit only `fork.pub`. More in
[the keys folder](../crates/verso-update/keys/README.md).

## Each release

1. Raise `version` in `Cargo.toml` (`0.7.0` → `0.7.1`), run
   `cargo update --workspace --offline` so `Cargo.lock` follows, and write `dist/release-notes/<version>.txt`. Verso
   shows these notes, so they also tell what a merge of the original brought.
2. Commit to `master`, with the tests passing (`cargo test` and
   `scripts/test-release.sh`).
3. `scripts/release.sh tag` pushes `master` and the tag `v<version>`. The
   Release workflow then builds a draft, which nobody else sees.
4. `scripts/release.sh publish` downloads the draft, asks for the key's
   password, signs and checks it, uploads the signature and publishes. From
   then on Verso offers it.

To sign with a key in another place, set `VERSO_SIGNING_KEY`. To try the
packaging without publishing, run `scripts/package.sh --allow-dirty` on a
computer that can build Verso for the Kindle ([CONTRIBUTING.md](../CONTRIBUTING.md)),
then `scripts/sign-release.sh`.

## Merging the original project

- **Version:** `Cargo.toml` conflicts. Keep the fork's version, raised above
  theirs if needed, and set `UPSTREAM_VERSION` in
  `crates/verso/src/update/mod.rs` to theirs. Only the dictionary list is
  checked against it. If they used a number the fork already has, their release
  notes conflict too: keep ours.
- **Keys and address:** keep `main.pub` and `backup.pub` deleted, and
  `RELEASES_URL` on this fork. Tests fail otherwise, and `release.sh tag`
  refuses.
- **Workflows:** the original's mirror, website and dictionary workflows are
  skipped here. `scripts/test-release.sh` checks that they still are.
- **Tags:** fetch the original with `--no-tags`, because a `v0.7.0` of theirs
  would clash with ours, and never run `git push --tags`: each new `v…` tag
  builds a draft release.

## Going back to the original Verso

Unpack its release zip over the Kindle drive, and delete
`verso/update/state.json`. That file remembers the newest version seen,
and the original would refuse its own updates as long as they are older.
