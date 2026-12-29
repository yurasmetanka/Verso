# Release and catalog keys

The minisign public keys every build of this fork trusts, built into the
binary by `build.rs`:

- `fork.pub`: signs every release of this fork. The original project's
  `main.pub` and `backup.pub` are left out on purpose, so none of its releases
  can replace this Verso. A merge that brings them, or a new key of theirs,
  back fails a test (`src/sign.rs`): delete the file again.
- `catalog.pub`: the original project's key for its dictionary catalog, which
  this fork reads too, and for nothing else. The app never trusts it for a
  release.

Only public keys belong here. The secret key stays on the owner's Mac,
password-protected and backed up. It was made with:

```sh
minisign -G -E -p crates/verso-update/keys/fork.pub -s ~/.minisign/verso-fork.key
```

`-E` matters: minisign 2 otherwise makes an SLH-DSA key, which Verso can't
read (its `.pub` starts with `U0y`, an Ed25519 one with `RW`).

If the secret key is lost, make a new pair, replace `fork.pub` and install the
next release by hand once. A build without `fork.pub` can't verify any release.
