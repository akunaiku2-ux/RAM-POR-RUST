//! Event bus: listener dipanggil di luar lock engine.

use std::sync::{Arc, Mutex};

use unimal_model::SyncMode;

/// Event yang dikirim ke UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreEvent {
    SyncStarted {
        mode: SyncMode,
    },
    SyncProgress {
        pages: u32,
        records: u64,
        total_estimate: Option<u64>,
    },
    SyncBackingOff {
        seconds: u32,
    },
    SyncPaused,
    SyncCompleted {
        records: u64,
        deleted: u64,
    },
    SyncFailed {
        error_code: String,
    },
    DownloadProgress {
        attachment_id: i64,
        received: u64,
        total: Option<u64>,
    },
    DownloadFinished {
        attachment_id: i64,
    },
    DownloadFailed {
        attachment_id: i64,
        error_code: String,
    },
    PortalSynced {
        snapshots: u32,
    },
    GradeChanged {
        count: u32,
    },
    DatabaseRecovered,
}

impl CoreEvent {
    /// Kode stabil event.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            CoreEvent::SyncStarted { .. } => "E_SYNC_STARTED",
            CoreEvent::SyncProgress { .. } => "E_SYNC_PROGRESS",
            CoreEvent::SyncBackingOff { .. } => "E_SYNC_BACKING_OFF",
            CoreEvent::SyncPaused => "E_SYNC_PAUSED",
            CoreEvent::SyncCompleted { .. } => "E_SYNC_COMPLETED",
            CoreEvent::SyncFailed { .. } => "E_SYNC_FAILED",
            CoreEvent::DownloadProgress { .. } => "E_DOWNLOAD_PROGRESS",
            CoreEvent::DownloadFinished { .. } => "E_DOWNLOAD_FINISHED",
            CoreEvent::DownloadFailed { .. } => "E_DOWNLOAD_FAILED",
            CoreEvent::PortalSynced { .. } => "E_PORTAL_SYNCED",
            CoreEvent::GradeChanged { .. } => "E_GRADE_CHANGED",
            CoreEvent::DatabaseRecovered => "E_DATABASE_RECOVERED",
        }
    }

    /// `true` bila event terminal (tidak boleh dibuang).
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            CoreEvent::SyncCompleted { .. }
                | CoreEvent::SyncFailed { .. }
                | CoreEvent::SyncPaused
                | CoreEvent::DownloadFinished { .. }
                | CoreEvent::DownloadFailed { .. }
        )
    }
}

type Listener = Arc<dyn Fn(CoreEvent) + Send + Sync>;

/// Bus event dengan daftar listener.
#[derive(Clone, Default)]
pub struct EventBus {
    listeners: Arc<Mutex<Vec<Listener>>>,
}

impl std::fmt::Debug for EventBus {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let count = self
            .listeners
            .lock()
            .map(|listeners| listeners.len())
            .unwrap_or(0);
        formatter
            .debug_struct("EventBus")
            .field("listeners", &count)
            .finish()
    }
}

impl EventBus {
    /// Mendaftarkan listener dan mengembalikan id-nya.
    pub fn subscribe<F>(&self, listener: F) -> u64
    where
        F: Fn(CoreEvent) + Send + Sync + 'static,
    {
        let Ok(mut listeners) = self.listeners.lock() else {
            return 0;
        };
        listeners.push(Arc::new(listener));
        listeners.len() as u64
    }

    /// Mengirim event ke seluruh listener; panic listener tidak menggagalkan pemanggil.
    pub fn emit(&self, event: CoreEvent) {
        let snapshot: Vec<Listener> = match self.listeners.lock() {
            Ok(listeners) => listeners.clone(),
            Err(_) => return,
        };
        for listener in snapshot {
            let result =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| listener(event.clone())));
            let _ = result;
        }
    }

    /// Melepas seluruh listener (dipakai `shutdown`).
    pub fn clear(&self) {
        if let Ok(mut listeners) = self.listeners.lock() {
            listeners.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn events_reach_every_listener() {
        let bus = EventBus::default();
        let counter = Arc::new(AtomicU32::new(0));
        let first = counter.clone();
        let second = counter.clone();
        bus.subscribe(move |_event| {
            first.fetch_add(1, Ordering::SeqCst);
        });
        bus.subscribe(move |_event| {
            second.fetch_add(1, Ordering::SeqCst);
        });
        bus.emit(CoreEvent::SyncPaused);
        assert_eq!(counter.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn panicking_listener_does_not_break_others() {
        let bus = EventBus::default();
        let counter = Arc::new(AtomicU32::new(0));
        bus.subscribe(|_event| panic!("listener rusak"));
        let clone = counter.clone();
        bus.subscribe(move |_event| {
            clone.fetch_add(1, Ordering::SeqCst);
        });
        bus.emit(CoreEvent::DatabaseRecovered);
        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }

    /// Setiap varian punya kode stabil unik dan hanya event terminal yang ditandai.
    #[test]
    fn every_event_has_unique_code_and_terminal_flag() {
        let all = [
            CoreEvent::SyncStarted {
                mode: SyncMode::QuickRecent,
            },
            CoreEvent::SyncProgress {
                pages: 1,
                records: 2,
                total_estimate: None,
            },
            CoreEvent::SyncBackingOff { seconds: 2 },
            CoreEvent::SyncPaused,
            CoreEvent::SyncCompleted {
                records: 1,
                deleted: 0,
            },
            CoreEvent::SyncFailed {
                error_code: "E_NETWORK".to_owned(),
            },
            CoreEvent::DownloadProgress {
                attachment_id: 1,
                received: 0,
                total: None,
            },
            CoreEvent::DownloadFinished { attachment_id: 1 },
            CoreEvent::DownloadFailed {
                attachment_id: 1,
                error_code: "E_NETWORK".to_owned(),
            },
            CoreEvent::PortalSynced { snapshots: 1 },
            CoreEvent::GradeChanged { count: 1 },
            CoreEvent::DatabaseRecovered,
        ];
        let mut codes: Vec<&str> = all.iter().map(CoreEvent::code).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), all.len(), "kode event duplikat");
        assert!(codes.iter().all(|code| code.starts_with("E_")));

        let terminal: Vec<&str> = all
            .iter()
            .filter(|event| event.is_terminal())
            .map(CoreEvent::code)
            .collect();
        let mut expected = vec![
            "E_SYNC_COMPLETED",
            "E_SYNC_FAILED",
            "E_SYNC_PAUSED",
            "E_DOWNLOAD_FINISHED",
            "E_DOWNLOAD_FAILED",
        ];
        expected.sort_unstable();
        let mut terminal = terminal;
        terminal.sort_unstable();
        assert_eq!(terminal, expected);
    }

    #[test]
    fn terminal_events_are_flagged() {
        assert!(
            CoreEvent::SyncCompleted {
                records: 1,
                deleted: 0
            }
            .is_terminal()
        );
        assert!(
            !CoreEvent::SyncProgress {
                pages: 1,
                records: 1,
                total_estimate: None
            }
            .is_terminal()
        );
        assert_eq!(CoreEvent::SyncPaused.code(), "E_SYNC_PAUSED");
    }

    #[test]
    fn clear_removes_listeners() {
        let bus = EventBus::default();
        let counter = Arc::new(AtomicU32::new(0));
        let clone = counter.clone();
        bus.subscribe(move |_event| {
            clone.fetch_add(1, Ordering::SeqCst);
        });
        bus.clear();
        bus.emit(CoreEvent::SyncPaused);
        assert_eq!(counter.load(Ordering::SeqCst), 0);
    }
}
