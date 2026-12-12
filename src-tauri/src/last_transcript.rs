//! The latest transcript on demand: the Paste Last Transcript shortcut,
//! `--paste-last-transcript` and `--copy-last-transcript`.

use std::sync::Arc;
use std::time::Duration;

use log::{error, info, warn};
use tauri::{AppHandle, Manager};

use crate::actions::ShortcutAction;
use crate::managers::audio::AudioRecordingManager;
use crate::managers::history::HistoryManager;
use crate::notices::{self, Notice, NoticeCode, NoticeSource};
use crate::utils::{self, PasteOutcome};

/// Lets the keys that asked for the paste come up: a modifier still held turns the paste into another shortcut.
const SETTLE: Duration = Duration::from_millis(150);

/// What a remote-control flag asks a running instance to do, if anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    Paste,
    Copy,
}

impl Request {
    pub fn from_args(args: &[String]) -> Option<Self> {
        if args.iter().any(|a| a == "--paste-last-transcript") {
            Some(Self::Paste)
        } else if args.iter().any(|a| a == "--copy-last-transcript") {
            Some(Self::Copy)
        } else {
            None
        }
    }

    pub fn run(self, app: &AppHandle) {
        match self {
            Self::Paste => paste(app),
            Self::Copy => crate::tray::copy_last_transcript(app),
        }
    }
}

pub struct PasteLastTranscriptAction;

impl ShortcutAction for PasteLastTranscriptAction {
    fn start(&self, _app: &AppHandle, _binding_id: &str, _shortcut_str: &str) {}

    // On release, so the shortcut's own keys are out of the paste's way.
    fn stop(&self, app: &AppHandle, _binding_id: &str, _shortcut_str: &str) {
        paste(app);
    }
}

/// Pastes the latest transcript into the focused app, off the calling thread.
pub fn paste(app: &AppHandle) {
    let app = app.clone();
    let spawned = std::thread::Builder::new()
        .name("paste-last".into())
        .spawn(move || {
            std::thread::sleep(SETTLE);
            paste_now(&app);
        });
    if let Err(err) = spawned {
        error!("Failed to start the paste thread: {err}");
    }
}

fn paste_now(app: &AppHandle) {
    let history = app.state::<Arc<HistoryManager>>();
    let entry = match history.get_latest_completed_entry() {
        Ok(Some(entry)) => entry,
        Ok(None) => {
            warn!("No transcript to paste yet");
            return;
        }
        Err(err) => {
            error!("Failed to read the latest transcript: {err}");
            return;
        }
    };
    let text = crate::tray::last_transcript_text(&entry);
    if text.trim().is_empty() {
        warn!("The latest transcript is empty; nothing to paste");
        return;
    }

    let code = match utils::paste(text.to_string(), app.clone()) {
        Ok(PasteOutcome::Pasted) => {
            info!("Pasted the latest transcript");
            notices::clear(app, NoticeSource::Dictation);
            return;
        }
        Ok(PasteOutcome::Blocked) => NoticeCode::PasteBlockedElevated,
        Err(err) => {
            error!("Failed to paste the latest transcript: {err}");
            NoticeCode::PasteFailed
        }
    };
    let notice = Notice::new(code, NoticeSource::Dictation);
    // A recording in progress owns the overlay.
    if app.state::<Arc<AudioRecordingManager>>().is_recording() {
        notices::raise_without_overlay(app, notice);
    } else {
        notices::raise(app, notice);
    }
}

#[cfg(test)]
mod tests {
    use super::Request;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn flags_map_to_requests() {
        assert_eq!(
            Request::from_args(&args(&["dicto", "--paste-last-transcript"])),
            Some(Request::Paste)
        );
        assert_eq!(
            Request::from_args(&args(&["dicto", "--copy-last-transcript"])),
            Some(Request::Copy)
        );
        assert_eq!(Request::from_args(&args(&["dicto", "--cancel"])), None);
    }
}
