# Changelog
All notable changes to this project will be documented in this file. See [conventional commits](https://www.conventionalcommits.org/) for commit guidelines.

- - -
## v6.6.1 - 2026-12-02
#### Bug Fixes
- (**opencv**) build against OpenCV 5.1 - (68d7a0c) - Neale Swinnerton

- - -

## v6.6.0 - 2026-12-02
#### Features
- (**client**) add on-failure desktop notifications - (de21787) - Neale Swinnerton
- (**web**) link to individual commits and jump to latest - (838e52b) - Neale Swinnerton
#### Miscellaneous Chores
- (**just**) require good commit signatures before a release - (369d529) - Neale Swinnerton

- - -

## v6.5.0 - 2026-11-03
#### Features
- (**web**) navigate the gallery with horizontal swipes - (8b4c0be) - Neale Swinnerton

- - -

## v6.4.1 - 2026-11-02
#### Bug Fixes
- (**web**) allow style selection and commit info on mobile - (5383f3d) - Neale Swinnerton

- - -

## v6.4.0 - 2026-11-02
#### Features
- (**web**) rename the current gallery style to plain and advertise h/l keys - (ced3c49) - Neale Swinnerton

- - -

## v6.3.0 - 2026-10-09
#### Features
- (**server**) serve gallery ui files with revalidated caching - (4ac7e75) - Neale Swinnerton
- (**web**) add the photo booth style - (2218a4c) - Neale Swinnerton
- (**web**) add the darkroom style - (92def4b) - Neale Swinnerton
- (**web**) add the newsroom style - (e6dff73) - Neale Swinnerton
- (**web**) add the terminal style - (a634367) - Neale Swinnerton
- (**web**) add the gallery wall style - (074713b) - Neale Swinnerton
- (**web**) move the gallery to shared ui scripts and a current style - (d32ffb1) - Neale Swinnerton
#### Bug Fixes
- (**packaging**) skip hidden files when installing the static tree - (fbea704) - Neale Swinnerton
- (**server**) revalidate the gallery page on every use - (5e8f8a1) - Neale Swinnerton
- (**web**) keep fonts from breaking styles and fix gallery regressions - (a2cf68b) - Neale Swinnerton
- (**web**) let each gallery style own its button and photo rules - (9b6c43b) - Neale Swinnerton
- (**web**) keep space for the commit overlay after clicking an arrow - (185be5d) - Neale Swinnerton
- (**web**) make arrow keys navigate chronologically - (923e575) - Neale Swinnerton
#### Miscellaneous Chores
- add .gitattributes - (9db7d9d) - Neale Swinnerton

- - -

## v6.2.1 - 2026-09-24
#### Bug Fixes
- (**notify**) show the login-required notification as an error - (b26db42) - Neale Swinnerton

- - -

## v6.2.0 - 2026-09-24
#### Features
- (**notify**) show a desktop notification when a login is required - (a35c281) - Neale Swinnerton

- - -

## v6.1.0 - 2026-09-09
#### Features
- (**packaging**) publish the .deb as part of a release - (787cbf5) - Neale Swinnerton
- (**packaging**) build and publish an Ubuntu package - (cba9e39) - Neale Swinnerton

- - -

## v6.0.0 - 2026-09-04
#### Features
- <span style="background-color: #d73a49; color: white; padding: 2px 6px; border-radius: 3px; font-weight: bold; font-size: 0.85em;">BREAKING</span>(**config**) reject unknown keys and test the sample against the schema - (5c01cc5) - Neale Swinnerton
#### Bug Fixes
- (**camera**) skip absent camera devices with a warning - (e8e9625) - Neale Swinnerton
#### Documentation
- (**config**) regenerate config.toml.sample from the current schema - (07aab5c) - Neale Swinnerton
- (**packaging**) note that packaging lives in the Justfile package recipe - (a85dbd0) - Neale Swinnerton

- - -

## v5.0.1 - 2026-09-03
#### Bug Fixes
- (**packaging**) sw1nn-makepkg-root / upload was being called twice. - (2cad481) - Neale Swinnerton

- - -

## v5.0.0 - 2026-09-03
#### Features
- (**notify**) show a desktop notification when an upload completes - (7a4a510) - Neale Swinnerton
- <span style="background-color: #d73a49; color: white; padding: 2px 6px; border-radius: 3px; font-weight: bold; font-size: 0.85em;">BREAKING</span>(**server**) serve /static/ from disk instead of the binary - (d6b9ee0) - Neale Swinnerton

- - -

## v4.1.0 - 2026-09-03
#### Features
- (**site**) replace the purple gradient with a photo background - (247e891) - Neale Swinnerton

- - -

## v4.0.0 - 2026-09-02
#### Features
- <span style="background-color: #d73a49; color: white; padding: 2px 6px; border-radius: 3px; font-weight: bold; font-size: 0.85em;">BREAKING</span>(**auth**) authenticate uploads with Authelia OIDC tokens - (da846dc) - Neale Swinnerton
- (**server**) limit concurrent uploads and shed with 429 - (9ec0bbf) - Neale Swinnerton
#### Bug Fixes
- (**logging**) log the library's events when RUST_LOG is unset - (ef33666) - Neale Swinnerton

- - -

## v3.0.0 - 2026-08-28
#### Features
- <span style="background-color: #d73a49; color: white; padding: 2px 6px; border-radius: 3px; font-weight: bold; font-size: 0.85em;">BREAKING</span>(**server**) authenticate uploads with bearer tokens - (701caee) - Neale Swinnerton
#### Bug Fixes
- (**config**) harden config loading - (4a15c6f) - Neale Swinnerton
- (**git**) handle non-UTF-8 commit messages - (d24106b) - Neale Swinnerton
- (**image**) avoid chyron panics on small images and non-ASCII revisions - (e06347e) - Neale Swinnerton
- (**logging**) fall back to stdout when journald is unavailable - (276ebca) - Neale Swinnerton
- (**segmentation**) write model atomically to prevent cache poisoning - (7d58611) - Neale Swinnerton
- (**server**) prevent path traversal in upload output path - (3a047b6) - Neale Swinnerton
- (**server**) store uploaded images with world-readable permissions - (6db703b) - Neale Swinnerton
#### Documentation
- (**server**) document upload authentication and access control - (ff996d0) - Neale Swinnerton

- - -

## v2.0.0 - 2026-08-26
#### Features
- <span style="background-color: #d73a49; color: white; padding: 2px 6px; border-radius: 3px; font-weight: bold; font-size: 0.85em;">BREAKING</span>(**cli**) replace lolcommits_upload with lolcommits-ctl - (2519022) - Neale Swinnerton

- - -

## v1.18.1 - 2026-08-26
#### Bug Fixes
- (**opencv**) pass engine argument to read_net_from_onnx on OpenCV 5 - (b434154) - Neale Swinnerton

- - -

## v1.18.0 - 2026-08-26
#### Build system
- (**arch**) correct package dependencies and detect OpenCV 5 - (b8a64b2) - Neale Swinnerton
- (**nix**) update inputs and fix pinned OpenCV 4.10 build - (9ea46d6) - Neale Swinnerton
#### Refactoring
- remove lolcommits_fixup - (c257851) - Neale Swinnerton
#### Miscellaneous Chores
- (**deps**) update dependencies to latest versions - (6920211) - Neale Swinnerton
- (**packaging**) update justfile. - (6e16139) - Neale Swinnerton
- (**packaging**) update source url. - (ddecf6c) - Neale Swinnerton

- - -

## v1.17.1 - 2026-06-19
#### Bug Fixes
- (**cli**) add FilePath value hint for config arg - (9c81f02) - Neale Swinnerton

- - -

## v1.17.0 - 2026-06-08
#### Features
- (**cli**) add shell completions for lolcommits_upload - (8025a45) - Neale Swinnerton
#### Miscellaneous Chores
- (**deps**) bump versions to latest major.minor - (27ca369) - Neale Swinnerton

- - -

## v1.16.0 - 2026-04-28
#### Miscellaneous Chores
- (**deps**) bump deps (opencv 0.98.2 required) - (2a061f2) - Neale Swinnerton

- - -

## v1.15.0 - 2026-04-28
#### Features
- (**fixup**) set file mtime to commit timestamp from PNG metadata - (21fd7d2) - Neale Swinnerton
- (**fixup**) log commit message for unresolved images - (a117b64) - Neale Swinnerton
#### Refactoring
- extract TIMESTAMP_FORMAT constant and fix unsafe cast - (f0bbdfe) - Neale Swinnerton
#### Miscellaneous Chores
- (**packaging**) use https for git source in PKGBUILD - (f336cd6) - Neale Swinnerton
- (**packaging**) remove sudo from makepkg hook - (64b9274) - Neale Swinnerton
- add Justfile with release recipe - (cfb4a9a) - Neale Swinnerton

- - -

## v1.14.0 - 2026-03-12
#### Features
- (**fixup**) add --no-guess and --glob CLI flags - (423cf58) - Neale Swinnerton
- (**fixup**) extend FixAction with GuessedExact/GuessedProfile variants - (922d42b) - Neale Swinnerton
- (**fixup**) add profile-based scoring for commit fingerprinting - (7a975d5) - Neale Swinnerton
- (**fixup**) add exact message matching for commit fingerprinting - (9f240a4) - Neale Swinnerton
- (**fixup**) add RepoProfile struct, stopwords, and tokenize function - (8384c26) - Neale Swinnerton
#### Documentation
- add commit fingerprinting implementation plan - (03c8c62) - Neale Swinnerton
- address spec review feedback for commit fingerprinting design - (81ee253) - Neale Swinnerton
- add commit fingerprinting design spec - (b85c379) - Neale Swinnerton
#### Build system
- (**deps**) add glob-match crate for filename filtering - (5b729b0) - Neale Swinnerton
#### Refactoring
- (**fixup**) deduplicate apply logic, fix missing cyan on guess output - (2a1b593) - Neale Swinnerton
- (**fixup**) use imported HashMap instead of fully-qualified path - (6cf7ddd) - Neale Swinnerton

- - -

## v1.13.0 - 2026-03-11
#### Features
- add lolcommits_fixup - (10342b0) - Neale Swinnerton

- - -

## v1.12.0 - 2026-03-06
#### Features
- (**metrics**) instrument upload pipeline, gallery gauges, and SSE connections - (c4b2365) - Neale Swinnerton
- (**metrics**) wire up /metrics endpoint and HTTP middleware - (d81dab0) - Neale Swinnerton
- (**metrics**) add prometheus metrics module with recorder, descriptions, helpers, and middleware - (9573d5a) - Neale Swinnerton
#### Build system
- (**deps**) bump dependency versions - (20e89ab) - Neale Swinnerton
#### Refactoring
- standardize xdg config pattern - (af62fbf) - Neale Swinnerton
#### Style
- apply cargo fmt - (b205a2e) - Neale Swinnerton

- - -

## v1.11.0 - 2026-01-15
#### Build system
- rename sw1nn-pkg-upload to sw1nn-pkg-ctl upload - (422bf22) - Neale Swinnerton

- - -

## v1.10.4 - 2025-12-22
#### Bug Fixes
- (**packaging**) change source url https -> ssh - (aa10fcc) - Neale Swinnerton

- - -

## v1.10.3 - 2025-12-22
#### Bug Fixes
- (**metadata**) use iTXt chunks for UTF-8 safe PNG metadata - (c9cb9b8) - Neale Swinnerton

- - -

## v1.10.2 - 2025-12-02
#### Bug Fixes
- (**config**) move burned_in_chyron setting to server config - (a37a62c) - Neale Swinnerton

- - -

## v1.10.1 - 2025-11-28
#### Bug Fixes
- (**systemd**) add cache directory for fontconfig - (be0e63f) - Neale Swinnerton

- - -

## v1.10.0 - 2025-11-28
#### Features
- (**server**) add log_output config option and --log CLI argument - (c7c96af) - Neale Swinnerton
#### Bug Fixes
- (**git**) respect git environment variables in repository operations - (f68c4b2) - Neale Swinnerton

- - -

## v1.9.0 - 2025-11-27
#### Refactoring
- (**config**) rename general to burned_in_chyron and make sections optional - (a66db61) - Neale Swinnerton

- - -

## v1.8.0 - 2025-11-27
#### Features
- (**client**) improve camera handling, error reporting, and message display - (7db0235) - Neale Swinnerton
#### Miscellaneous Chores
- (**pkg**) update PKGBUILD repo urls - (2533d97) - Neale Swinnerton
#### Style
- fix clippy warnings - (623e5cd) - Neale Swinnerton

- - -

## v1.7.1 - 2025-11-21
#### Bug Fixes
- (**gallery**) improve timestamp layout and fix new image badge - (2361c74) - Neale Swinnerton
- (**gallery**) update timestamp when images refresh - (bdec53f) - Neale Swinnerton
#### Miscellaneous Chores
- output server version at startup - (d0eb72c) - Neale Swinnerton

- - -

## v1.7.0 - 2025-11-20
#### Features
- (**daemon**) add --version flag support - (a50d4f7) - Neale Swinnerton
#### Build system
- (**packaging**) update PKGBUILD for renamed binary - (556ef22) - Neale Swinnerton
#### Refactoring
- (**client**) rename lolcommits binary to lolcommits_upload - (c92ce40) - Neale Swinnerton

- - -

## v1.6.0 - 2025-11-20
#### Features
- (**daemon**) output version on startup - (b6df24c) - Neale Swinnerton

- - -

## v1.5.0 - 2025-11-20
#### Features
- (**ui**) add colorful client output with server URL - (c0e2787) - Neale Swinnerton
- (**ui**) add date display for lolcommit images - (a61ae52) - Neale Swinnerton
#### Bug Fixes
- (**ui**) suppress colored output when tracing is enabled - (913b2f0) - Neale Swinnerton
#### Refactoring
- rename 'sha' to 'revision' throughout codebase - (247be1e) - Neale Swinnerton
#### Miscellaneous Chores
- (**direnv**) make direnv pick up stuff from parent - (209f021) - Neale Swinnerton

- - -

## v1.4.0 - 2025-11-19
#### Features
- (**camera**) gracefully handle camera busy state - (021606c) - Neale Swinnerton

- - -

## v1.3.1 - 2025-11-18
#### Miscellaneous Chores
- (**version**) v1.3.0 - (c407a19) - Neale Swinnerton

- - -

## v1.3.0 - 2025-11-18
#### Miscellaneous Chores
- (**pkg**) use sudo for sw1nn-makepkg-chroot - (66291d7) - Neale Swinnerton

- - -

## v1.2.0 - 2025-11-18
#### Features
- (**pkg**) use sw1nn-makepkg-chroot - (2ec6450) - Neale Swinnerton

- - -

## v1.1.1 - 2025-11-18
#### Tests
- isolate XDG directory tests with temp-env - (e188515) - Neale Swinnerton
#### Refactoring
- (**test**) eliminate directory-changing in git tests - (5b0aed5) - Neale Swinnerton

- - -

## v1.1.0 - 2025-11-18
#### Features
- (**build**) add SSH agent forwarding to chroot builds - (ec4a93f) - Neale Swinnerton
#### Refactoring
- (**git**) use revparse for SHA resolution - (fae513f) - Neale Swinnerton
#### Miscellaneous Chores
- (**pkg**) ignore build .log file - (7bf621b) - Neale Swinnerton

- - -

## v1.0.0 - 2025-11-18
#### Refactoring
- <span style="background-color: #d73a49; color: white; padding: 2px 6px; border-radius: 3px; font-weight: bold; font-size: 0.85em;">BREAKING</span>(**cli**) accept only SHA, retrieve message from git - (25cdd2f) - Neale Swinnerton

- - -

## v0.7.1 - 2025-11-17
#### Bug Fixes
- (**pkg**) rename build-chroot.sh -> build_chroot.sh - (faac2f5) - Neale Swinnerton

- - -

## v0.7.0 - 2025-11-17
#### Miscellaneous Chores
- (**pkg**) Get the build working - (2ba41c0) - Neale Swinnerton

- - -

## v0.6.3 - 2025-11-17
#### Bug Fixes
- (**pkg**) add llvm to PKGBUILD - (165eef5) - Neale Swinnerton

- - -

## v0.6.2 - 2025-11-17
#### Bug Fixes
- (**pkg**) add llvm-libs to PKGBUILD - (882e853) - Neale Swinnerton

- - -

## v0.6.1 - 2025-11-17
#### Bug Fixes
- correct package for AlgorithmHint - (d4d9f11) - Neale Swinnerton

- - -

## v0.6.0 - 2025-11-16
#### Features
- (**build**) add automatic OpenCV version detection for cvt_color API - (e4bcbdf) - Neale Swinnerton
- (**logging**) add journald support for systemd service deployment - (e055e76) - Neale Swinnerton
#### Miscellaneous Chores
- (**packaging**) add build-chroot.sh for clean Arch Linux builds - (dc31ce0) - Neale Swinnerton

- - -

## v0.5.0 - 2025-11-16
#### Features
- (**config**) add configurable bind address and port for server - (7da829b) - Neale Swinnerton

- - -

## v0.4.0 - 2025-11-16
#### Features
- (**config**) implement hierarchical config file search - (6be855a) - Neale Swinnerton
- (**config**) add --config flag to specify custom config file - (6d01fbd) - Neale Swinnerton

- - -

## v0.3.0 - 2025-11-16
#### Build system
- (**nix**) pin OpenCV to 4.10.0 with compatibility fixes - (59eac8b) - Neale Swinnerton

- - -

## v0.2.1 - 2025-11-15
#### Bug Fixes
- (**packaging**) disable LTO to resolve OpenCV linking errors - (51b7f63) - Neale Swinnerton
#### Tests
- (**git**) create temporary git repo fixture for tests - (902c595) - Neale Swinnerton
#### Build system
- (**packaging**) add .gitignore for Arch Linux build artifacts - (63ffdfc) - Neale Swinnerton

- - -

## v0.2.0 - 2025-11-15
#### Features
- (**config**) add configurable directories for images and models - (c9ce400) - Neale Swinnerton
- (**gallery**) add non-disruptive new image notifications - (ecbf81a) - Neale Swinnerton
- (**server**) add SSE auto-refresh for gallery and fix display issues - (5f2eaa9) - Neale Swinnerton
#### Refactoring
- (**paths**) use AsRef<Path> for path function parameters - (2effa03) - Neale Swinnerton

- - -

## v0.1.0 - 2025-11-15
#### Features
- (**background**) Replace OpenCV compositing with image crate - (d8e4dc4) - Neale Swinnerton
- (**background**) Add ML-based background segmentation with U2Net - (b6d5793) - Neale Swinnerton
- (**camera**) support device paths and symlinks for camera identification - (b3e6d19) - Neale Swinnerton
- (**capture**) implement atomic file writes using tempfile crate - (2caf24f) - Neale Swinnerton
- (**chyron**) format large diff stats with k/M suffixes - (7289478) - Neale Swinnerton
- (**chyron**) make chyron overlay optional with config and CLI flags - (d9ef580) - Neale Swinnerton
- (**chyron**) Change info line color to grey - (7a85c28) - Neale Swinnerton
- (**chyron**) Add transparent background and SHA display - (95a56a7) - Neale Swinnerton
- (**chyron**) Add colorized git stats to right side - (dd6b389) - Neale Swinnerton
- (**chyron**) Improve conventional commit display - (842a5b2) - Neale Swinnerton
- (**config**) Add XDG-compliant configuration file support - (d46c3b1) - Neale Swinnerton
- (**image**) Center person in frame using mask center of mass - (21fb058) - Neale Swinnerton
- (**metadata**) add parsed diff stats and configurable gallery title - (15e499d) - Neale Swinnerton
- (**metadata**) embed commit metadata in PNG files - (5a770b1) - Neale Swinnerton
- (**nix**) Add flake.nix - (649bae9) - Neale Swinnerton
- (**segmentation**) add MD5 checksum verification for model downloads - (e9d903a) - Neale Swinnerton
- (**server**) add web gallery viewer with carousel interface - (e9755d0) - Neale Swinnerton
- Add per-element font configuration with fallback - (dc1ee6f) - Neale Swinnerton
- Use fontconfig for font resolution by name - (fb05de1) - Neale Swinnerton
- Add XDG-compliant background image path resolution - (f39780b) - Neale Swinnerton
- add chyron overlay and conventional commit parsing - (d19eace) - Neale Swinnerton
- initial implementation of lolcommits-rs - (22cac04) - Neale Swinnerton
#### Bug Fixes
- (**packaging**) correct repository URL in PKGBUILD - (e537631) - Neale Swinnerton
#### Revert
- Restore edition 2024 and use let-chains syntax - (8d9d139) - Neale Swinnerton
#### Documentation
- expand configuration section with detailed options and background path resolution - (0e8630a) - Neale Swinnerton
- update README for binary rename and tmpfiles config location - (e0b7abb) - Neale Swinnerton
- Add sample configuration files - (63a45ff) - Neale Swinnerton
#### Tests
- Add unit tests for git, image_processor, and segmentation modules - (858a1fa) - Neale Swinnerton
#### Build system
- add Arch Linux packaging and release automation - (e44007f) - Neale Swinnerton
- Use rust-overlay to read rust-toolchain.toml - (1178eea) - Neale Swinnerton
- Add cargo-llvm-cov support to flake.nix - (e7618a4) - Neale Swinnerton
#### Refactoring
- (**arch**) move image processing from client to server - (10feb4f) - Neale Swinnerton
- (**build**) Reorganize flake.nix dependencies by purpose - (9d1957a) - Neale Swinnerton
- (**cli**) use --chyron and --no-chyron flags for chyron control - (0e287d4) - Neale Swinnerton
- (**config**) restructure configuration into logical sections - (d5ccd53) - Neale Swinnerton
- (**error**) eliminate string interpolation in error variants - (91e3060) - Neale Swinnerton
- (**error**) simplify Display implementation using Debug formatter - (aa69673) - Neale Swinnerton
- (**error**) simplify Result and Error types with wildcard imports - (e8c451d) - Neale Swinnerton
- (**git**) encapsulate diff stats in DiffStats and CommitMetadata structs - (085b230) - Neale Swinnerton
- (**git**) use --numstat for reliable diff stat parsing - (509fec4) - Neale Swinnerton
- (**segmentation**) improve model download error handling and validation - (c6ab260) - Neale Swinnerton
- extract server and capture modules from binaries - (d3ff145) - Neale Swinnerton
- rename lolcommits-rs to lolcommits throughout codebase - (b36259b) - Neale Swinnerton
- Move model to XDG_CACHE_HOME and use xdg crate consistently - (b543ca2) - Neale Swinnerton
- Rename blur_background to replace_background - (b153abb) - Neale Swinnerton
#### Miscellaneous Chores
- (**lint**) apply cargo fmt and clippy fixes - (c8d0ec1) - Neale Swinnerton
- (**lint**) apply cargo fmt and clippy fixes - (5f6081e) - Neale Swinnerton
- Remove .claude/settings.local.json from version control - (993d42e) - Neale Swinnerton

- - -

Changelog generated by [cocogitto](https://github.com/cocogitto/cocogitto).