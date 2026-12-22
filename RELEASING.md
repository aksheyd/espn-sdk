# Releasing

A release publishes three packages from one tag:

- `espn_sdk` on crates.io
- `espn-sdk` on PyPI
- `espn-sdk` on npm

`.github/workflows/release.yml` does the work. It holds no tokens. Each registry trusts the workflow through OpenID Connect.

## One-time setup

1. In the GitHub repository settings, create an environment named `release`. Under deployment branches and tags, allow only tags that match `v*`.
2. On crates.io, open `espn_sdk`, then Settings, then Trusted Publishing. Add a GitHub publisher: owner `aksheyd`, repository `espn-sdk`, workflow `release.yml`, environment `release`.
3. On PyPI, open `espn-sdk`, then Publishing. Add a GitHub publisher with the same owner, repository, workflow `release.yml`, and environment `release`.
4. On npm, open `espn-sdk`, then Settings, then Trusted Publisher. Choose GitHub Actions with the same owner, repository, workflow `release.yml`, and environment `release`.

## Prove the builds

Before the first tag, and after any change to the build setup, run the workflow by hand: Actions, then `release`, then Run workflow on `main`. A manual run runs `just check`, builds five wheels, the sdist, and five Node binaries, and publishes nothing.

## Release

1. Set the same version in all three manifests:
   - `crates/espn_sdk/Cargo.toml`, `version`
   - `crates/espn_sdk_py/pyproject.toml`, `version`
   - `crates/espn_sdk_node/package.json`, `version`
   Set the same version in the other `Cargo.toml` files, and add the release to `CHANGELOG.md`.
2. Run `cargo check` so `Cargo.lock` picks up the new version, then `just check-version vX.Y.Z` and `just check`.
3. Merge the change to `main`.
4. Tag that commit and push the tag:

   ```bash
   git tag vX.Y.Z
   git push origin vX.Y.Z
   ```

Only a plain `vX.Y.Z` tag publishes. Pre-release tags such as `v1.0.0-rc.1` are rejected. Each publish job fails when the tag differs from its package's version, and no publish job starts until every build passes.

5. crates.io and PyPI publish directly. npm stages the package with `npm stage publish`, so it is not public yet. Approve it on npmjs.com under the package's staged versions, or run `npm stage list espn-sdk` and `npm stage approve <stage-id>`, which asks for 2FA.

## When a job fails

Re-run only the failed jobs from the workflow run page. Each publish job skips a version that its registry already has, so a re-run finishes the registries that were missed and leaves the others alone.

Never delete and re-push a tag. A registry version cannot be replaced. If a release is broken, fix it on `main` and release the next patch version.
