# lolcommits

A Rust implementation of [lolcommits](https://lolcommits.github.io/) - automatically capture webcam snapshots when you make git commits!

## Overview

`lolcommits` integrates with your git workflow to take a photo using your webcam every time you commit. Each snapshot is annotated with commit information including:

- Commit message and SHA
- Repository name
- Diff statistics
- Conventional commit type badge (feat, fix, chore, etc.)

The tool uses OpenCV for face detection and segmentation to replace the background, creating fun and personalized commit snapshots that are stored locally in `~/.local/share/lolcommits/`.

## Features

- **Webcam Integration**: Automatically captures photos during git commits
- **Face Detection**: Uses OpenCV DNN with face segmentation models
- **Background Replacement**: Applies customizable background colors/images
- **Commit Type Badges**: Displays conventional commit type badges on snapshots
- **Configurable**: Customize colors, fonts, and image processing settings via TOML config
- **Automatic Cleanup**: Optional systemd-tmpfiles integration for managing old snapshots

## Installation

### Building from Source

```bash
cargo build --release
```

### Git Hook Setup

To automatically capture snapshots on every commit, add this project as a git post-commit hook:

```bash
# In your repository
echo '#!/bin/sh' > .git/hooks/post-commit
echo 'lolcommits-ctl upload --quiet' >> .git/hooks/post-commit
chmod +x .git/hooks/post-commit
```

## Usage

The client is `lolcommits-ctl`:

```bash
# Sign in once per machine (opens your browser to approve the device)
lolcommits-ctl login

# Capture and upload a snapshot for HEAD
lolcommits-ctl upload

# Any git revision works
lolcommits-ctl upload HEAD~1

# Re-upload a revision that was already captured
lolcommits-ctl upload --force

# Exit 0 instead of failing when the camera is in use (useful in a git hook)
lolcommits-ctl upload --quiet

# Discard the stored credentials
lolcommits-ctl logout
```

Uploads are authenticated, so `lolcommits-ctl login` must be run once on each
machine. The access token is refreshed silently for as long as the refresh
token is valid; when it is not, the upload fails with:

```
error: not logged in or session expired
       run: lolcommits-ctl login
```

That is the intended behaviour in a git hook — the hook runs in your terminal
in response to `git commit`, so you are there to act on it.

### Shell Completions

Packaged installs ship completions for bash, zsh and fish. To generate them
yourself:

```bash
lolcommits-ctl completions zsh > ~/.zsh/completions/_lolcommits-ctl
```

## Configuration

Configuration is stored in `~/.config/lolcommits/config.toml`. The tool will automatically create a default configuration file on first run if none exists.

> [!IMPORTANT]
> Configuration is parsed strictly. An unknown or misspelled key is a startup
> error, not a silently ignored line, so a typo cannot leave you running a
> default you did not intend. The error names the offending key.
>
> A copy of `assets/config.toml.sample` is a valid starting point: every
> uncommented value in it is the built-in default.

### Configuration Options

Below are all available configuration options with their default values:

```toml
# Default font used for all text unless overridden by specific font options
default_font_name = "monospace"

# Optional: Override fonts for specific text elements
# message_font_name = "Arial"
# info_font_name = "DejaVu Sans"
# sha_font_name = "Courier New"
# stats_font_name = "Liberation Sans"

# Background image specification
# Can be either:
# - An absolute path (starts with /): "/path/to/your/background.png"
# - A basename (no /): "mybackground" searches for mybackground.png in XDG data dirs
# Default: "background" (searches for background.png in standard locations)
background_path = "/home/user/.local/share/lolcommits/background.png"

# Camera device (usually "0" for built-in webcam)
# Can be a numeric index or device path
camera_device = "0"

# Number of frames to capture before taking the final snapshot
# (allows the camera to adjust white balance and exposure)
camera_warmup_frames = 3

# When to raise a desktop notification: true, false, or "on-failure"
desktop_notifications = true

# Opacity of the information overlay (0.0 = transparent, 1.0 = opaque)
chyron_opacity = 0.75

# Font size for the commit message title
title_font_size = 28.0

# Font size for commit info (SHA, stats, repo name)
info_font_size = 18.0

# Whether to center the detected person in the frame
center_person = true
```

### Font Configuration

The font system uses a hierarchical fallback approach:

1. **default_font_name** - The base font used for all text elements
2. **Specific font overrides** - Optional per-element font customization:
   - `message_font_name` - Commit message text
   - `info_font_name` - Repository and commit information
   - `sha_font_name` - Commit SHA hash
   - `stats_font_name` - Diff statistics

If a specific font is not set, it falls back to `default_font_name`. This allows you to easily change all fonts at once or customize individual elements.

### Camera Configuration

- **camera_device**: Set to the device identifier for your webcam. Can be:
  - A numeric index as a string (e.g., "0" for built-in cameras, "1" for external)
  - A device path (e.g., "/dev/video0" on Linux)
  - A device name or URL for network cameras
- **camera_warmup_frames**: Number of frames to capture and discard before taking the final snapshot. This gives the camera time to adjust exposure and white balance, resulting in better image quality.

### Notifications

- **desktop_notifications**: Controls when `lolcommits-ctl upload` raises a
  freedesktop.org desktop notification. Three values are accepted:

  - `true` (the default) — notify after a successful upload, giving the
    repository, abbreviated commit SHA and subject, and also when the session
    has expired.
  - `"on-failure"` — notify on every failure instead: no camera device, a busy
    camera, a capture error, an unreachable daemon, a rejected upload, an
    expired session. Success stays silent.
  - `false` — never notify.

  This matters most in a git hook, where `lolcommits-ctl` is otherwise silent.
  Under `"on-failure"` a successful upload is silent.

  Nothing is uploaded when the capture fails, so without `"on-failure"` a
  missing or busy camera leaves no trace beyond the hook's stderr, which a
  fire-and-forget hook discards. `--quiet` still exits 0 for a busy camera, but
  `"on-failure"` then says the snapshot was skipped.

  Notifications are best-effort: on a machine with no notification daemon the
  failure is logged and ignored, and the upload still exits with its own status.

### Visual Customization

- **background_path**: Specifies the background image for compositing. The face detection system will segment you from the webcam capture and composite you over this background. Can be specified in two ways:
  - **Absolute path** (starts with `/`): Direct path to the image file, e.g., `/home/user/pictures/bg.png`
  - **Basename** (no `/`): Searches for `{basename}.png` in XDG data directories, checking these locations in order:
    - `$XDG_DATA_HOME/{basename}.png` (typically `~/.local/share/{basename}.png`)
    - `$XDG_DATA_HOME/backgrounds/{basename}.png`
    - `$XDG_DATA_HOME/pixmaps/{basename}.png`
    - `$XDG_DATA_HOME/wallpapers/{basename}.png`
    - Same pattern in `/usr/local/share/` and `/usr/share/`
  
  Example: `background_path = "mybackground"` will search for `mybackground.png` in the above locations.

- **chyron_opacity**: Controls transparency of the text overlay (0.0-1.0)
- **title_font_size**: Size of the commit message text
- **info_font_size**: Size of the metadata text (SHA, stats, repo)
- **center_person**: When enabled, the detected face is centered in the frame

### Example Custom Configuration

```toml
# Use a fancy font for the commit message
default_font_name = "monospace"
message_font_name = "Liberation Serif"

# Use a different camera (can be index or device path)
camera_device = "1"

# Larger fonts for high-DPI displays
title_font_size = 42.0
info_font_size = 24.0

# More subtle overlay
chyron_opacity = 0.5
```

## Server Deployment

`lolcommitsd` serves the gallery and receives uploads from `lolcommits-ctl`. It
is designed to run behind a reverse proxy.

### Network binding

By default the server binds `127.0.0.1:3000`, so it is only reachable through a
reverse proxy on the same host. Set `bind_address`/`bind_port` to change this.

```toml
[server]
bind_address = "127.0.0.1"
bind_port = 3000
```

> [!NOTE]
> `/api/upload` authenticates every request in the application, so a
> non-loopback bind does not expose an unauthenticated upload endpoint. The
> gallery is unauthenticated by design either way, so still keep the daemon
> behind a proxy you control.

### Static assets

The gallery page, its `/static/` assets and its `/ui/` scripts and styles are
read from disk at request time, not compiled into the binary. The
`lolcommits-server` package installs them to `/usr/share/lolcommits/static`,
which is the default. The page and `/ui/` (served from the `ui/`
subdirectory) are sent with `Cache-Control: no-cache`, so a new release reaches
browsers at once.

```toml
[server]
static_dir = "/usr/share/lolcommits/static"
```

`LOLCOMMITS_STATIC_ROOT` overrides `static_dir`, so a development run can serve
the in-tree copy without touching the installed config:

```sh
LOLCOMMITS_STATIC_ROOT=assets/static cargo run --bin lolcommitsd
```

> [!NOTE]
> The daemon starts even when the directory is missing, logging a warning and
> serving `404` for the gallery. The API endpoints are unaffected. Check the
> startup log after an upgrade if the gallery goes blank.

### Gallery links and navigation

Each commit has its own link, `/commit/<revision>`. The gallery reads the
revision from the path, so the same page serves every commit link and no
server-side lookup is needed. A short revision works too, so a hash copied from
`git log` opens the right commit. A revision with no image left (an image
cleanup removed it) falls back to the latest commit.

The address bar follows the gallery: it always names the shown commit, so the
link can be copied at any time. Each navigation adds a history entry, so the
browser's Back and Forward buttons walk the commits that were visited.

| Key | Action |
| --- | --- |
| `h` / `←` | older commit |
| `l` / `→` | newer commit |
| `Shift+G` | latest commit |
| `Space` | toggle commit info (Plain style only) |

The `«` button in the pill jumps to the latest commit, for pointer and touch
use.

> [!NOTE]
> Vimium maps `G` to scroll-to-bottom and consumes the key before the page sees
> it. To use `Shift+G` with Vimium, unmap it for the gallery host in Vimium's
> custom key mappings:
>
> ```
> @include https://gallery.example.com/*
> unmap G
> ```

### Upload authentication

`POST /api/upload` requires an OpenID Connect access token issued to the
`lolcommits-cli` client. `lolcommits-ctl login` obtains one with the device
authorization grant (RFC 8628); the daemon verifies it offline against the
issuer's cached JWKS. No introspection or userinfo call is made per request, so
uploads do not depend on the identity provider being reachable.

Both sides read the same `[auth]` section:

```toml
[auth]
issuer = "https://auth.example.net"
client_id = "lolcommits-cli"
required_group = "lolcommits"   # server only

# Endpoint URLs are derived from `issuer` unless set explicitly:
# jwks_url = "https://auth.example.net/jwks.json"
# device_authorization_url = "https://auth.example.net/api/oidc/device-authorization"
# token_url = "https://auth.example.net/api/oidc/token"
# scopes = ["openid", "profile", "groups", "offline_access"]
```

The client must be registered as a **public** client (no client secret, token
endpoint auth method `none`) with the `device_code` and `refresh_token` grants.

The daemon checks, in order: the RS256 signature against the JWKS key matching
the token's `kid`; `iss`; `client_id`; `exp`/`nbf` with 60s of leeway; and
finally that `groups` contains `required_group`. A request with no usable
bearer token gets `401`; a valid token whose holder lacks the group gets `403`.
Uploads are logged with the caller's `sub` and `preferred_username`; token
contents are never logged.

> [!IMPORTANT]
> Authorization is on `groups`, never on `scp`. The client is public, so a
> caller can request any scope it likes — only the issuer controls group
> membership. `required_group` is matched exactly, so a broad group such as
> `admins` grants nothing on its own.

> [!NOTE]
> The `aud` claim is empty on device-grant tokens from some issuers (Authelia
> among them), so `client_id` is what stops a token minted for another service
> being replayed here. Do not replace that check with an `aud` check without
> first confirming against a live token that `aud` is populated.

#### Client credential storage

`lolcommits-ctl` stores its tokens in the Secret Service (GNOME Keyring,
KWallet, KeePassXC). On a headless host with no Secret Service provider it
falls back to a `0600` file at `$XDG_STATE_HOME/lolcommits/tokens.json`.

### Upload concurrency limit

Each accepted upload is processed in the background (image decode plus ONNX
segmentation), which is CPU and memory intensive. `max_concurrent_uploads`
caps how many run at once; while every slot is in use, further uploads are shed
with `429 Too Many Requests` instead of queueing unbounded work. It defaults to
`4` and must be at least 1.

```toml
[server]
max_concurrent_uploads = 4
```

### Gallery access control

The gallery and the read endpoints are unauthenticated, for browsers. Only
`/api/upload` is gated, and it is gated in the application.

> [!WARNING]
> Do not put an interactive SSO forward-auth middleware in front of this vhost.
> `lolcommits-ctl` cannot follow a login redirect, so it would break every
> upload, and it turns a health probe's expected `200` into a `302`. If the
> gallery needs to be private, serve it from a separate vhost from
> `/api/upload` rather than gating them together.

> [!NOTE]
> Do not expose `/metrics` through the public proxy; scrape it over loopback.

## Automatic Cleanup

For information on setting up automatic cleanup of old lolcommit images using systemd-tmpfiles, see [docs/automatic-cleanup.md](docs/automatic-cleanup.md).
