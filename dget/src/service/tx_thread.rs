use std::{
    fs::{self, read_dir},
    path::Path,
    sync::mpsc::{self},
};

use log::{debug, error, info, warn};
use notify::RecursiveMode;
use notify_debouncer_full::new_debouncer;

use crate::{
    core::{FS_DEBOUNCE_DURATION, paths::Paths, query::Query, transfer::Transfer},
    error::{
        DgetError::{self},
        TransferErrorKind,
    },
    traits::FileSerializable,
};

pub struct TxThread;

impl TxThread {
    pub fn run() {
        // NOTE: expects are used for unrecoverable errors
        let paths = Paths::new().expect("should be able to get project paths");

        Self::check_data_dir(&paths);

        let (tx, rx) = mpsc::channel();

        let mut debouncer = new_debouncer(FS_DEBOUNCE_DURATION, None, tx)
            .expect("should be able to create a new notify debouncer");

        debouncer
            .watch(paths.project_dirs.data_dir(), RecursiveMode::Recursive)
            .expect("should be able to watch the data directory");

        info!("watching: {:?}", paths.project_dirs.data_dir());
        for notify_result in rx {
            match notify_result {
                Ok(events) => {
                    for event in events {
                        if event.kind.is_remove() {
                            // don't need to check deleted files
                            // TODO: does not work on macOS
                            continue;
                        }
                        let Some(event_path) = event.paths.last() else {
                            warn!("No paths for event: {event:?}");
                            continue;
                        };
                        debug!("handling event for path: '{:?}'", event_path);
                        let Some(event_path_parent) = event_path.parent() else {
                            warn!("path: '{:?}' has no parent", event_path);
                            continue;
                        };
                        let result = match event_path_parent {
                            _ if event_path_parent == &paths.query_dir_path => {
                                Self::on_query_file_event(&event_path)
                            }
                            _ if event_path_parent == &paths.transfer_dir_path => {
                                Self::on_transfer_file_event(&event_path)
                            }
                            _ => {
                                continue;
                            }
                        };
                        if let Err(e) = result {
                            error!("TxThread error for {event_path:?}: {e}")
                        }
                    }
                }
                Err(e) => {
                    error!("TxThread notify error: {e:?}");
                    continue;
                }
            };
        }
    }

    fn on_query_dir_event(query_dir_path: &Path) -> Result<(), DgetError> {
        let files = read_dir(query_dir_path)?;

        for file in files {
            let file = match file {
                Ok(f) => f,
                Err(e) => {
                    error!("ReadDir file error: {e}");
                    continue;
                }
            };

            if let Err(e) = Self::on_query_file_event(&file.path()) {
                error!("query file event error: {e}");
                continue;
            }
        }

        Ok(())
    }

    fn on_query_file_event(query_file_path: &Path) -> Result<(), DgetError> {
        info!("handling event for query file: '{query_file_path:?}'");
        let mut query = Query::from_file_path(query_file_path)?;

        query.send_request_if_necessary()?;

        query.send_response_if_necessary()?;

        Ok(())
    }

    fn on_transfer_file_event(transfer_file_path: &Path) -> Result<(), DgetError> {
        info!("handling event for transfer file: '{transfer_file_path:?}'");
        let mut transfer = Transfer::from_file_path(transfer_file_path)?;
        if transfer.done
            && transfer // TODO: maybe remove this
                .outgoing_chunk_indices
                .values()
                .all(|s| s.is_empty())
        {
            return Ok(());
        }

        if transfer.am_initiator {
            transfer.send_file_sender_requests_if_necessary()?;
        }

        if transfer.am_sender {
            transfer.send_file_sender_responses_if_necessary()?;

            transfer.send_file_receiver_requests_if_necessary()?;
        }

        if transfer.am_receiver {
            transfer.send_file_receiver_responses_if_necessary()?;

            transfer.send_chunk_transfer_requests_if_necessary()?;

            transfer.finalize_transfer_if_possible()?;
        }

        transfer.send_chunk_transfer_responses_if_necessary()?;

        Ok(())
    }

    fn check_data_dir(paths: &Paths) {
        info!("checking: {:?}", paths.project_dirs.data_dir());
        if let Err(e) = Self::on_query_dir_event(&paths.query_dir_path) {
            error!("Query Directory event error: {e}");
        }
        for file in
            read_dir(&paths.transfer_dir_path).expect("should be able to read transfer directory")
        {
            let file = match file {
                Ok(f) => f,
                Err(e) => {
                    error!("cannot read file in transfer directory: {e}");
                    continue;
                }
            };
            if let Err(e) = Self::on_transfer_file_event(&file.path()) {
                error!("on_transfer_file_event error: {e}");
                continue;
            }
        }
    }
}
