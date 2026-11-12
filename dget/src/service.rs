use std::thread;

use crate::{
    error::DgetError,
    service::{rx_thread::RxThread, tx_thread::TxThread},
};

mod rx_thread;
mod tx_thread;

pub struct Service {}
impl Service {
    pub fn run() -> Result<(), DgetError> {
        let rx_thread_handle = thread::spawn(move || RxThread::run().expect("abc"));
        let tx_thread_handle = thread::spawn(move || TxThread::run());
        rx_thread_handle.join().expect("xyz");
        tx_thread_handle.join().expect("f");
        Ok(())
    }
}
