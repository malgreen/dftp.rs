use std::thread;

use log::info;

use crate::{
    error::DgetError,
    service::{rx_thread::RxThread, tx_thread::TxThread},
};

mod rx_thread;
mod tx_thread;

pub struct Service {}
impl Service {
    pub fn run() -> Result<(), DgetError> {
        info!("starting service");
        let rx_thread_handle = thread::spawn(move || RxThread::run());
        let tx_thread_handle = thread::spawn(move || TxThread::run());
        rx_thread_handle.join().unwrap();
        tx_thread_handle.join().unwrap();
        Ok(())
    }
}
