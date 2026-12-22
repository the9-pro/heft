# Updates: the contract between releases and the client

Releases are built by `.github/workflows/release.yml` from a `vX.Y.Z` tag. This file is what the in-app updater may rely on. Changing anything here means changing the workflow, `tools/release-manifest.py` and the client together; a new manifest field is fine, a removed or renamed one needs `schema` raised.

## Addresses

| What | URL |
|---|---|
| Manifest of the latest stable release | `https://github.com/the9-pro/heft/releases/latest/download/latest.json` |
| Its signature | `https://github.com/the9-pro/heft/releases/latest/download/latest.json.minisig` |
| An asset of a given release | `https://github.com/the9-pro/heft/releases/download/vX.Y.Z/<name>` (the manifest gives the full URL) |

`releases/latest` answers with a 302 redirect to `objects.githubusercontent.com` (or `release-assets.githubusercontent.com`); follow redirects. It never points at a prerelease or a draft: the workflow publishes a release only after every file is uploaded, so `latest.json` and the assets it names are always there together. Before the first release the URL returns 404: treat that as "no update".

Fetch `latest.json` and `latest.json.minisig` both from the `latest/download` URLs; if a release is published between the two requests, the signature check fails and the client simply tries again later.

## Assets of a release

| File | Contents |
|---|---|
| `Heft-windows-x64.exe` | the application, a single executable; the updater installs this |
| `Heft-windows-x64.zip` | `heft.exe`, `LICENSE`, `THIRD_PARTY.md`, `THIRD_PARTY_LICENSES.html` |
| `Heft-macos-arm64.zip` | `Heft.app` (made with `ditto -c -k --keepParent`, so it unpacks to `Heft.app/`); the updater installs this |
| `Heft-macos-arm64.dmg` | `Heft.app` and a link to `/Applications`, for people |
| `Heft-macos-x64.zip`, `Heft-macos-x64.dmg` | the same for Intel Macs; may be missing from a release |
| `SHA256SUMS.txt` | `sha256sum` lines for every file above and `latest.json` |
| `latest.json` | the manifest below |
| `<file>.minisig` | minisign signature of each file above |

## Manifest `latest.json`

```json
{
  "schema": 1,
  "product": "The9Pro Heft",
  "version": "0.2.0",
  "tag": "v0.2.0",
  "prerelease": false,
  "pub_date": "2026-11-20T12:00:00Z",
  "release_url": "https://github.com/the9-pro/heft/releases/tag/v0.2.0",
  "notes": "Markdown release notes",
  "platforms": {
    "windows-x86_64": {
      "url": "https://github.com/the9-pro/heft/releases/download/v0.2.0/Heft-windows-x64.exe",
      "name": "Heft-windows-x64.exe",
      "format": "exe",
      "size": 31457280,
      "sha256": "64 lowercase hex digits",
      "signature": "untrusted comment: ...\nRU...\ntrusted comment: file:Heft-windows-x64.exe version:0.2.0\n...\n",
      "codesigned": false
    },
    "macos-aarch64": { "...": "same fields, format app-zip" },
    "macos-x86_64": { "...": "same fields, format app-zip" }
  }
}
```

- `schema`: 1. A client that sees a larger number it does not know must not update, only offer `release_url`.
- `version`: semver without `v`, equal to `version` in the workspace `Cargo.toml` at that tag (the workflow refuses a tag that differs), so the client compares it with its own version: `CARGO_PKG_VERSION` for a build of its release tag, `CARGO_PKG_VERSION` + `-dev` for any other build (`HEFT_SEMVER` from `crates/heft/build.rs`). A development build of 0.1.0 is therefore older than the release 0.1.0. A hyphen means a prerelease (`0.3.0-beta.1`); `latest.json` from `releases/latest` is never one.
- `platforms` keys: `windows-x86_64`, `macos-aarch64`, `macos-x86_64` (`{os}-{std::env::consts::ARCH}`). A key can be missing (the Intel macOS build is optional): then there is no update for that platform in this release.
- `format`: `exe` (replace the running executable) or `app-zip` (a zip holding `Heft.app/`).
- `signature`: the full text of `<name>.minisig`, the same file that is published next to the asset.
- `codesigned`: whether the asset has an Authenticode signature (Windows) or Developer ID signature with notarization (macOS). Informational.
- `notes`: Markdown, may be empty. The section of the version in `CHANGELOG.md`; without one, the message of the tag.

Unknown fields must be ignored.

## Verification

The public key is `tools/update-key.pub`; compile it into the client (`include_str!("../../../tools/update-key.pub")` or its second line as a constant):

```
untrusted comment: minisign public key FBDDAF6A7ADE06B9
RWS5Bt56aq/d+7Mabl/VJwZzsSkB7SHwtvxOMd49CbA+DT7qoX4xiHIQ
```

Signatures are made by minisign 0.12 with its default, prehashed Ed25519 (`ED`: Ed25519 over BLAKE2b-512 of the file; the signature line starts with `RU`). The Rust crate [`minisign-verify`](https://crates.io/crates/minisign-verify) verifies them (`PublicKey::from_base64`, `Signature::decode`, `PublicKey::verify(bytes, &sig, false)`); it also checks the global signature over the trusted comment.

The client must, in this order:

1. Download `latest.json` and `latest.json.minisig`; verify the signature of the exact bytes of `latest.json` with the built-in key. Stop on failure.
2. Parse the manifest; stop if `schema` is unknown.
3. Offer the update only if `version` is greater than the running version by semver precedence (never install an equal or older version, which also blocks replaying an old signed manifest).
4. Download `platforms[key].url`; check that the size equals `size`, that the SHA-256 equals `sha256`, and that `signature` verifies over the downloaded bytes with the built-in key, and that its trusted comment is `file:<name> version:<version>` of this manifest. Stop on any mismatch and delete the download.
5. Install: Windows `exe` by renaming the running executable aside and moving the new one into its place (as `tools/install.ps1` does), macOS `app-zip` by unpacking next to the current bundle and swapping the `.app` directories. Downloads go to a temporary file in the same directory as the target, so the final move is a rename.

The client downloads assets only from URLs that start with `https://github.com/the9-pro/heft/releases/download/`, and sends no headers about the machine (User-Agent `Heft/<version>`).

Trusted comments: assets `file:<name> version:<version>`, `latest.json` and `SHA256SUMS.txt` the same with their own name.

## The client

`crates/heft/src/update.rs` (this contract), `update_install.rs` (install, cleanup of `<name>.<time>.old` at the next start, and of `.download` and `.old.unpack` a day later: they may belong to another window at work; `<time>` is in Unix seconds), `update_ui.rs` (check 5 s after start and every 6 hours unless turned off, the dot on the version, the *About and updates* page). It installs only when it can: not from a cargo `target` folder, not into a folder it cannot write (Program Files), on macOS only inside an `.app`; otherwise, and for an unknown `schema`, it links to `release_url`. If another window or an installer has put a newer copy in place meanwhile, it leaves that copy alone and offers the restart.

Requests go through the proxy of the environment (`HTTPS_PROXY` and others) or else the system's (a setup script is not run) and trust the certificates the system trusts; safety rests on the signatures, not on TLS. A download that receives nothing for 30 seconds fails and can be retried. Failed automatic checks are silent; after a week of them the page says so and links to the releases.

Testing against a local server works only in a debug build: `HEFT_UPDATE_URL=http://127.0.0.1:<port>/` (other addresses are ignored) and `HEFT_UPDATE_PUBKEY=<base64 key>`. That code is under `#[cfg(debug_assertions)]`, so a release build has neither variable and always uses the address and the key compiled in.

## Keys

- Public key: `tools/update-key.pub` (key id `FBDDAF6A7ADE06B9`).
- Secret key: the GitHub Actions secret `HEFT_UPDATE_KEY` (the whole minisign secret key file, unencrypted), plus an offline copy kept by the maintainers. It is never committed.
- Rotating the key: ship a client release that trusts both keys, then switch the secret, then drop the old key from a later client. A client that only knows a lost key can no longer update itself; the user downloads a new version by hand.
