//! Desktop notifications for the outcome of an upload.
//!
//! `lolcommits-ctl upload` normally runs from a git `post-commit` hook with
//! logging off and, when the hook is fire-and-forget, its output discarded.
//! A successful upload is otherwise silent, and so is a failed one: no camera,
//! an expired session, an unreachable daemon. This module turns the outcome
//! into a freedesktop.org notification on the session bus.
//!
//! What is notified is chosen by `client.desktop_notifications`: `true`
//! reports success and a missing login, `"on-failure"` reports every failure
//! instead, and `false` stays silent.

use crate::config::NotificationPolicy;
use crate::error::Error;
use std::{sync::mpsc, time::Duration};

const APP_NAME: &str = "lolcommits";
const SUMMARY: &str = "lolcommits uploaded";
const FAILED_SUMMARY: &str = "lolcommits failed";
const LOGIN_REQUIRED_BODY: &str = "Not logged in or session expired. Run: lolcommits-ctl login";
const ERROR_ICON: &str = "dialog-error";
const WARNING_ICON: &str = "dialog-warning";

/// How long to wait for the notification daemon to accept the notification.
///
/// zbus sets no reply timeout of its own, so a daemon that owns the bus name
/// but never answers would block the commit hook indefinitely. The upload has
/// already finished by then, so a wedged daemon must cost the hook a few
/// seconds rather than the whole commit.
const SHOW_TIMEOUT: Duration = Duration::from_secs(5);

/// Characters of the revision shown, matching `git log --abbrev-commit`.
const SHORT_SHA_LEN: usize = 7;

/// Characters of the commit subject kept. Long enough for a conventional
/// commit summary, short enough that the notification daemon does not elide it
/// at a width we cannot predict.
const MAX_SUBJECT_LEN: usize = 72;

/// Characters of a failure body kept. A server error body can be an entire
/// HTML page and a device list can name every camera that was tried; the
/// daemon cannot show either in a toast, so the useful beginning is kept and
/// the rest is dropped.
const MAX_BODY_LEN: usize = 140;

/// The facts a successful upload reports.
pub struct Upload<'a> {
    pub repo_name: &'a str,
    pub revision: &'a str,
    pub message: &'a str,
}

/// Post a desktop notification for a successful upload.
///
/// Failures are logged and discarded rather than returned. The upload has
/// already succeeded by the time this runs, and a machine with no notification
/// daemon — a headless build box, a bare tty — must still see the commit hook
/// exit 0.
pub fn upload_succeeded(policy: NotificationPolicy, upload: &Upload<'_>) {
    if !policy.notifies_success() {
        tracing::debug!("Notification policy does not report success, not notifying");
        return;
    }

    show(Notification {
        summary: SUMMARY,
        body: notification_body(upload),
        severity: Severity::Info,
    });
}

/// Post a desktop notification for a failed run, when the configured policy
/// asks for one.
///
/// What counts as a failure is decided by the policy: a camera that was absent
/// or busy, a daemon that could not be reached and a rejected upload are all
/// reported under `"on-failure"`, and a missing login is reported under both
/// `"on-failure"` and `true`. A failure to show the notification itself is
/// logged and discarded, so the caller's own error is the one the hook exits
/// with.
pub fn failure(policy: NotificationPolicy, error: &Error) {
    let Some(notification) = notification_for(policy, error) else {
        tracing::debug!(%error, "Notification policy does not report this failure");
        return;
    };

    show(notification);
}

/// The notification a failure deserves, if the policy asks for one.
fn notification_for(policy: NotificationPolicy, error: &Error) -> Option<Notification> {
    if matches!(error, Error::NotLoggedIn) {
        return policy.notifies_login_required().then(|| Notification {
            summary: FAILED_SUMMARY,
            body: LOGIN_REQUIRED_BODY.to_owned(),
            severity: Severity::Error,
        });
    }

    if !policy.notifies_failure() {
        return None;
    }

    Some(Notification {
        summary: FAILED_SUMMARY,
        // Shorten before escaping: a cut made after escaping could leave a
        // half-written entity such as `&am`, which the daemon shows literally.
        body: escape_markup(&shorten(&failure_body(error), MAX_BODY_LEN)),
        severity: Severity::Warning,
    })
}

fn is_camera_failure(error: &Error) -> bool {
    matches!(
        error,
        Error::Camera(_)
            | Error::NoCameraDeviceAvailable { .. }
            | Error::CameraBusy { .. }
            | Error::CameraDeviceNotFound { .. }
            | Error::CameraInvalidDevicePath { .. }
            | Error::CameraSymlinkResolution { .. }
            | Error::NoCompatibleCameraFormat
            | Error::CameraFrameDecode { .. }
            | Error::UnknownCameraFormat { .. }
    )
}

/// Body text for a failure, written for someone reading a toast rather than a
/// terminal: plain prose, and no Rust debug output.
fn failure_body(error: &Error) -> String {
    match error {
        Error::NoCameraDeviceAvailable { devices } => {
            format!(
                "No camera device available (tried: {}).",
                devices.join(", ")
            )
        }
        Error::CameraBusy { device } => format!("Camera {device} is busy."),
        Error::NoCompatibleCameraFormat => "No supported camera format was available.".to_owned(),
        Error::CameraFrameDecode { .. } => "The camera frame could not be decoded.".to_owned(),
        error if is_camera_failure(error) => "Capture failed.".to_owned(),
        Error::UploadFailed { status, body } => format!("Server returned {status}: {body}"),
        Error::ServerConnectionFailed { url, .. } => format!("Could not reach {url}."),
        _ => "lolcommits could not run.".to_owned(),
    }
}

struct Notification {
    summary: &'static str,
    body: String,
    severity: Severity,
}

#[derive(Clone, Copy, Debug)]
enum Severity {
    Info,
    Warning,
    Error,
}

fn show(notification: Notification) {
    let Notification {
        summary,
        body,
        severity,
    } = notification;
    tracing::debug!(summary, body = %body, ?severity, "Showing desktop notification");

    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        // The handle is dropped here rather than returned: on XDG it carries no
        // Drop impl, so this does not wait for the user to dismiss anything.
        let mut notification = notify_rust::Notification::new();
        notification.appname(APP_NAME).summary(summary).body(&body);
        match severity {
            Severity::Info => {}
            Severity::Warning => {
                notification.icon(WARNING_ICON);
            }
            Severity::Error => {
                // Critical urgency keeps the notification on screen until dismissed:
                // uploads stay broken until the user logs in again.
                notification
                    .icon(ERROR_ICON)
                    .urgency(notify_rust::Urgency::Critical);
            }
        }
        let shown = notification.show().map(drop);

        let _ = sender.send(shown);
    });

    // The thread is left to finish on its own if it outlives the wait: it holds
    // nothing the caller needs, and exiting the process ends it.
    match receiver.recv_timeout(SHOW_TIMEOUT) {
        Ok(Ok(())) => {}
        Ok(Err(error)) => tracing::warn!(%error, "Could not show desktop notification"),
        Err(error) => tracing::warn!(%error, "Gave up waiting for the notification daemon"),
    }
}

/// Build the notification body: repository, abbreviated revision and subject.
fn notification_body(upload: &Upload<'_>) -> String {
    let repo = escape_markup(upload.repo_name);
    let sha: String = upload.revision.chars().take(SHORT_SHA_LEN).collect();
    let subject = escape_markup(&shorten(upload.message, MAX_SUBJECT_LEN));

    format!("{repo} {sha} — {subject}")
}

/// The first line of `text`, trimmed to `limit` characters with an ellipsis.
fn shorten(text: &str, limit: usize) -> String {
    let first_line = text.lines().next().unwrap_or_default().trim();

    if first_line.chars().count() <= limit {
        return first_line.to_owned();
    }

    let kept: String = first_line.chars().take(limit - 1).collect();
    format!("{kept}…")
}

/// Escape the characters a notification daemon advertising `body-markup` reads
/// as XML. Without this a commit subject such as `fix: allow a<b` loses
/// everything from the `<` onwards.
fn escape_markup(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    fn upload<'a>(revision: &'a str, message: &'a str) -> Upload<'a> {
        Upload {
            repo_name: "lolcommits-rs",
            revision,
            message,
        }
    }

    fn no_camera_device() -> Error {
        Error::NoCameraDeviceAvailable {
            devices: vec!["/dev/video0".to_owned(), "/dev/video2".to_owned()],
        }
    }

    fn notification(policy: NotificationPolicy, error: &Error) -> Result<Notification, String> {
        notification_for(policy, error)
            .ok_or_else(|| format!("policy {policy:?} must report {error:?}"))
    }

    fn no_notification(policy: NotificationPolicy, error: &Error) -> TestResult {
        if notification_for(policy, error).is_some() {
            return Err(format!("policy {policy:?} must not report {error:?}").into());
        }
        Ok(())
    }

    #[test]
    fn body_has_repo_short_sha_and_subject() {
        let body = notification_body(&upload(
            "e907082f1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f",
            "chore(version): v4.0.0",
        ));

        assert_eq!(body, "lolcommits-rs e907082 — chore(version): v4.0.0");
    }

    #[test]
    fn body_uses_only_the_first_line_of_the_message() {
        let body = notification_body(&upload(
            "e907082f1c2d3e4f",
            "feat: add notifications\n\nA longer explanation nobody wants in a toast.\n",
        ));

        assert_eq!(body, "lolcommits-rs e907082 — feat: add notifications");
    }

    #[test]
    fn body_survives_a_revision_shorter_than_the_abbreviation() {
        let body = notification_body(&upload("e907", "fix: something"));

        assert_eq!(body, "lolcommits-rs e907 — fix: something");
    }

    #[test]
    fn text_is_kept_whole_when_short_enough() {
        let short = "a".repeat(MAX_SUBJECT_LEN);

        assert_eq!(shorten(&short, MAX_SUBJECT_LEN), short);
    }

    #[test]
    fn text_is_truncated_with_an_ellipsis_when_too_long() {
        let long = "a".repeat(MAX_SUBJECT_LEN + 10);
        let truncated = shorten(&long, MAX_SUBJECT_LEN);

        assert_eq!(truncated.chars().count(), MAX_SUBJECT_LEN);
        assert!(truncated.ends_with('…'));
    }

    #[test]
    fn text_truncates_on_a_character_boundary() {
        let long = "é".repeat(MAX_SUBJECT_LEN + 10);
        let truncated = shorten(&long, MAX_SUBJECT_LEN);

        assert_eq!(truncated.chars().count(), MAX_SUBJECT_LEN);
    }

    #[test]
    fn text_of_an_empty_message_is_empty() {
        assert_eq!(shorten("", MAX_SUBJECT_LEN), "");
    }

    #[test]
    fn markup_characters_in_the_subject_are_escaped() {
        let body = notification_body(&upload("e907082f", "fix: allow a<b && c>d"));

        assert_eq!(
            body,
            "lolcommits-rs e907082 — fix: allow a&lt;b &amp;&amp; c&gt;d"
        );
    }

    #[test]
    fn on_failure_reports_an_absent_camera() -> TestResult {
        let notification = notification(NotificationPolicy::OnFailure, &no_camera_device())?;

        assert_eq!(notification.summary, FAILED_SUMMARY);
        assert!(matches!(notification.severity, Severity::Warning));
        assert_eq!(
            notification.body,
            "No camera device available (tried: /dev/video0, /dev/video2)."
        );
        Ok(())
    }

    #[test]
    fn on_failure_reports_a_busy_camera() -> TestResult {
        let error = Error::CameraBusy {
            device: "/dev/video0".to_owned(),
        };

        let notification = notification(NotificationPolicy::OnFailure, &error)?;

        assert_eq!(notification.body, "Camera /dev/video0 is busy.");
        Ok(())
    }

    #[test]
    fn on_failure_reports_a_camera_with_no_usable_format() -> TestResult {
        let notification = notification(
            NotificationPolicy::OnFailure,
            &Error::NoCompatibleCameraFormat,
        )?;

        assert_eq!(
            notification.body,
            "No supported camera format was available."
        );
        Ok(())
    }

    #[test]
    fn on_failure_reports_a_frame_decode_panic() -> TestResult {
        let error = Error::CameraFrameDecode {
            detail: "index out of bounds".to_owned(),
        };

        let notification = notification(NotificationPolicy::OnFailure, &error)?;

        assert_eq!(notification.body, "The camera frame could not be decoded.");
        Ok(())
    }

    #[test]
    fn on_failure_does_not_show_debug_output_for_an_unknown_camera_error() -> TestResult {
        let error = Error::UnknownCameraFormat {
            format: "XVID".to_owned(),
        };

        let notification = notification(NotificationPolicy::OnFailure, &error)?;

        assert_eq!(notification.body, "Capture failed.");
        Ok(())
    }

    #[test]
    fn on_failure_reports_a_rejected_upload() -> TestResult {
        let error = Error::UploadFailed {
            status: 500,
            body: "boom".to_owned(),
        };

        let notification = notification(NotificationPolicy::OnFailure, &error)?;

        assert_eq!(notification.body, "Server returned 500: boom");
        Ok(())
    }

    #[test]
    fn on_failure_reports_any_other_failure_without_debug_output() -> TestResult {
        let notification = notification(
            NotificationPolicy::OnFailure,
            &Error::HttpError { status: 502 },
        )?;

        assert_eq!(notification.body, "lolcommits could not run.");
        Ok(())
    }

    #[test]
    fn upload_error_bodies_are_escaped_for_markup() -> TestResult {
        let error = Error::UploadFailed {
            status: 400,
            body: "bad <field> & worse".to_owned(),
        };

        let notification = notification(NotificationPolicy::OnFailure, &error)?;

        assert_eq!(
            notification.body,
            "Server returned 400: bad &lt;field&gt; &amp; worse"
        );
        Ok(())
    }

    #[test]
    fn on_failure_reports_an_unreachable_daemon() -> TestResult {
        // Port 0 cannot accept a connection, so this fails without touching a
        // real server.
        let source = reqwest::blocking::Client::new()
            .get("http://127.0.0.1:0")
            .send()
            .err()
            .ok_or("a request to port 0 must fail")?;
        let error = Error::ServerConnectionFailed {
            url: "http://127.0.0.1:0".to_owned(),
            source,
        };

        let notification = notification(NotificationPolicy::OnFailure, &error)?;

        assert_eq!(notification.body, "Could not reach http://127.0.0.1:0.");
        Ok(())
    }

    #[test]
    fn a_long_failure_body_is_shortened() -> TestResult {
        let error = Error::UploadFailed {
            status: 502,
            body: "x".repeat(1000),
        };

        let notification = notification(NotificationPolicy::OnFailure, &error)?;

        assert_eq!(notification.body.chars().count(), MAX_BODY_LEN);
        assert!(notification.body.ends_with('…'));
        Ok(())
    }

    #[test]
    fn success_policy_reports_no_camera_failure() -> TestResult {
        no_notification(NotificationPolicy::OnSuccess, &no_camera_device())
    }

    #[test]
    fn success_policy_reports_no_upload_failure() -> TestResult {
        let error = Error::UploadFailed {
            status: 500,
            body: "boom".to_owned(),
        };

        no_notification(NotificationPolicy::OnSuccess, &error)
    }

    #[test]
    fn success_policy_still_reports_a_missing_login() -> TestResult {
        let notification = notification(NotificationPolicy::OnSuccess, &Error::NotLoggedIn)?;

        assert_eq!(notification.summary, FAILED_SUMMARY);
        assert!(matches!(notification.severity, Severity::Error));
        assert_eq!(notification.body, LOGIN_REQUIRED_BODY);
        Ok(())
    }

    #[test]
    fn on_failure_reports_a_missing_login_with_critical_urgency() -> TestResult {
        let notification = notification(NotificationPolicy::OnFailure, &Error::NotLoggedIn)?;

        assert!(matches!(notification.severity, Severity::Error));
        assert_eq!(notification.body, LOGIN_REQUIRED_BODY);
        Ok(())
    }

    #[test]
    fn off_reports_nothing_at_all() -> TestResult {
        for error in [
            Error::NotLoggedIn,
            no_camera_device(),
            Error::UploadFailed {
                status: 500,
                body: "boom".to_owned(),
            },
        ] {
            no_notification(NotificationPolicy::Off, &error)?;
        }
        Ok(())
    }
}
