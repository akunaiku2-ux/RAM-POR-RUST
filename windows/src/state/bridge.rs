//! Jembatan UI ↔ `unimal-core`: langganan event, operasi async di thread
//! terpisah dengan runtime tokio sendiri, dan parsing snapshot Portal.

use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use unimal_core::{CoreEvent, EngineConfig, UnimalEngine};
use unimal_model::{
    KhsCourse, KrsCourse, PortalKind, PortalSnapshot, PortalTransportStatus, ScheduleEntry, SyncMode,
};
use zeroize::Zeroize;

/// Status unduhan per lampiran.
#[derive(Debug, Clone, PartialEq)]
pub enum DownloadUi {
    Running { received: u64, total: Option<u64> },
    Done(String),
    Failed(String),
}

/// Keadaan sinkronisasi yang diperbarui dari event bus engine.
#[derive(Debug, Clone, Default)]
pub struct SyncUiState {
    pub running: bool,
    pub mode: Option<SyncMode>,
    pub pages: u32,
    pub records: u64,
    pub last_error: Option<String>,
    pub downloads: HashMap<i64, DownloadUi>,
}

/// Pesan hasil operasi async dari thread-spawn ke loop UI.
#[allow(clippy::enum_variant_names)]
pub enum AsyncMsg {
    ProbeDone(Result<PortalTransportStatus, String>),
    LoginDone(Result<String, String>),
    DownloadDone(i64, Result<String, String>),
    SetsSyncDone(Result<usize, String>),
}

/// Membuka engine pada jalur portable/terpasang.
pub fn open_engine(
    data_dir: &std::path::Path,
    cache_dir: &std::path::Path,
    app_version: &str,
) -> Result<Arc<UnimalEngine>, unimal_core::UnimalError> {
    let config = EngineConfig::new(
        data_dir.to_path_buf(),
        cache_dir.to_path_buf(),
        app_version,
    );
    UnimalEngine::initialize(config)
}

/// Mendaftarkan listener event engine ke [`SyncUiState`].
pub fn subscribe_events(engine: &Arc<UnimalEngine>, ui: Arc<Mutex<SyncUiState>>) {
    engine.events().subscribe(move |event| {
        let Ok(mut state) = ui.lock() else {
            return;
        };
        match event {
            CoreEvent::SyncStarted { mode } => {
                state.running = true;
                state.mode = Some(mode);
                state.last_error = None;
            }
            CoreEvent::SyncProgress {
                pages, records, ..
            } => {
                state.pages = pages;
                state.records = records;
            }
            CoreEvent::SyncBackingOff { .. } => {}
            CoreEvent::SyncPaused | CoreEvent::SyncCompleted { .. } => {
                state.running = false;
            }
            CoreEvent::SyncFailed { error_code } => {
                state.running = false;
                state.last_error = Some(error_code);
            }
            CoreEvent::DownloadProgress {
                attachment_id,
                received,
                total,
            } => {
                state.downloads.insert(
                    attachment_id,
                    DownloadUi::Running { received, total },
                );
            }
            CoreEvent::DownloadFinished { attachment_id } => {
                // Indikator berjalan berhenti di event ini; jalur lokal
                // datang dari AsyncMsg::DownloadDone / muat ulang detail.
                state.downloads.remove(&attachment_id);
            }
            CoreEvent::DownloadFailed {
                attachment_id,
                error_code,
            } => {
                state
                    .downloads
                    .insert(attachment_id, DownloadUi::Failed(error_code));
            }
            CoreEvent::PortalSynced { .. } | CoreEvent::GradeChanged { .. } => {}
            CoreEvent::DatabaseRecovered => {}
        }
    });
}

fn fresh_runtime() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Runtime::new().map_err(|e| e.to_string())
}

/// Probe transport Portal di thread latar (tidak memblokir UI).
pub fn spawn_probe(engine: Arc<UnimalEngine>, tx: Sender<AsyncMsg>) {
    std::thread::spawn(move || {
        let result = fresh_runtime().and_then(|rt| {
            rt.block_on(async move {
                engine
                    .probe_portal_transport()
                    .await
                    .map_err(|e| e.code().to_owned())
            })
        });
        let _ = tx.send(AsyncMsg::ProbeDone(result));
    });
}

/// Login Portal + sinkronisasi di thread latar. Password di-zeroize setelah use.
pub fn spawn_login(
    engine: Arc<UnimalEngine>,
    username: String,
    mut password: String,
    tx: Sender<AsyncMsg>,
) {
    std::thread::spawn(move || {
        let result = fresh_runtime().and_then(|rt| {
            rt.block_on(async move {
                let result = match engine.portal_login_and_sync(&username, &password).await {
                    Ok(summary) => Ok(format!(
                        "{}:{}:{}",
                        summary.snapshots_written, summary.grade_changes, summary.parser_mode
                    )),
                    Err(err) => Err(err.code().to_owned()),
                };
                password.zeroize();
                result
            })
        });
        let _ = tx.send(AsyncMsg::LoginDone(result));
    });
}

/// Unduh lampiran di thread latar (hasil akhir juga datang via event).
pub fn spawn_download(engine: Arc<UnimalEngine>, attachment_id: i64, tx: Sender<AsyncMsg>) {
    std::thread::spawn(move || {
        let result = fresh_runtime().and_then(|rt| {
            rt.block_on(async move {
                engine
                    .download_attachment(attachment_id)
                    .await
                    .map_err(|e| e.code().to_owned())
            })
        });
        let _ = tx.send(AsyncMsg::DownloadDone(attachment_id, result));
    });
}

/// Sinkronisasi daftar set RAMA di thread latar.
pub fn spawn_sync_sets(engine: Arc<UnimalEngine>, tx: Sender<AsyncMsg>) {
    std::thread::spawn(move || {
        let result = fresh_runtime().and_then(|rt| {
            rt.block_on(async move {
                engine
                    .sync_rama_sets()
                    .await
                    .map_err(|e| e.code().to_owned())
            })
        });
        let _ = tx.send(AsyncMsg::SetsSyncDone(result));
    });
}

/// Jadwal gabungan dari snapshot Portal tersimpan (payload jadwal).
pub fn schedules_from_snapshots(snapshots: &[PortalSnapshot]) -> Vec<ScheduleEntry> {
    let mut entries = Vec::new();
    for snap in snapshots {
        if snap.kind != PortalKind::Schedule {
            continue;
        }
        if let Ok(parsed) = serde_json::from_str::<Vec<ScheduleEntry>>(&snap.payload_json) {
            entries.extend(parsed);
        }
    }
    entries
}

/// Mata kuliah KHS + IPS dari snapshot KHS terbaru, bila dapat diurai.
pub fn khs_from_snapshots(snapshots: &[PortalSnapshot]) -> Option<(Vec<KhsCourse>, Option<f64>)> {
    let snap = snapshots.iter().find(|s| s.kind == PortalKind::Khs)?;
    serde_json::from_str::<(Vec<KhsCourse>, Option<f64>)>(&snap.payload_json).ok()
}

/// Mata kuliah KRS dari snapshot KRS terbaru, bila dapat diurai.
pub fn krs_from_snapshots(snapshots: &[PortalSnapshot]) -> Option<Vec<KrsCourse>> {
    let snap = snapshots.iter().find(|s| s.kind == PortalKind::Krs)?;
    serde_json::from_str::<Vec<KrsCourse>>(&snap.payload_json).ok()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_schedule_snapshot_payload() {
        let payload = serde_json::json!([{
            "day": "senin", "start_minute": 480, "end_minute": 580,
            "course_name": "Contoh", "room": null, "lecturer": null
        }])
        .to_string();
        let snapshots = vec![PortalSnapshot {
            kind: PortalKind::Schedule,
            payload_json: payload,
            source_is_https: true,
            parser_mode: "verified_native".to_owned(),
            fetched_at_ms: 0,
        }];
        let entries = schedules_from_snapshots(&snapshots);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].course_name, "Contoh");
    }
}
