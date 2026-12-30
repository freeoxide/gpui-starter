# scripts: build, package and release steps

Run them from the repo root, through `just` where a recipe exists.

| Job | Scripts | Called by |
|---|---|---|
| macOS app | `macos-dev-app.sh`, `run-macos-dev-app.sh` | `just mac` |
| macOS release | `create-release-app.sh` | `release.yml`, `ci.yml` |
| macOS disk image | `create-dmg.sh` | `release.yml` |
| Linux packages | `build-deb.sh`, `build-rpm.sh`, `build-appimage.sh`, `build-flatpak.sh` | `release.yml`, `just` |
| Arch package | `gen-pkgbuild.sh` | `release.yml` |
| Linux setup | `install-linux-deps.sh` (build packages), `install-linux.sh` (shipped in the tarball) | CI, users |
| Windows packages | `build-windows-portable.sh`, `build-windows-installer.sh` | `release.yml`, `just` |
| Cross-check for Windows | `windows-dev-env.sh` | by hand |
| Browser build | `wasm-cc-env.sh` | `just wasm-check`, `wasm/build.sh`, `ci.yml` |
| Update manifest | `generate-manifest.sh`, `normalize-version.sh` | `release.yml`; `normalize-version.sh` also from `ci.yml` and `just` |
| Generator crate | `stage-cli-crate.sh` | `cli-release.yml`, `ci.yml` |
| Icons and licences | `gen-icons.sh`, `notices.sh` | by hand, `just notices` |
| Generator model | `tla-audit.sh` | `just tla-audit`, `ci.yml` |
| Local gpui-query | `toggle-gpui-query.sh` | `just` |
| Documentation | `check-docs.py` | `just docs-check`, `ci.yml` |
| CI caches | `cleanup-gha-caches.sh` | `ci.yml` |

Installer definitions are in `../packaging/`. The release process is in
[../docs/releasing.md](../docs/releasing.md).

## Check

`bash -n` on a changed script, then the `just` recipe that calls it.
