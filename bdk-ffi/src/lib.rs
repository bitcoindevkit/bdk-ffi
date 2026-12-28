mod bitcoin;
mod descriptor;
mod electrum;
mod error;
mod esplora;
mod keys;
mod kyoto;
mod macros;
mod signer;
mod store;
mod tx_builder;
mod types;
mod wallet;

#[cfg(test)]
mod tests;

use crate::bitcoin::FeeRate;
use crate::bitcoin::OutPoint;

uniffi::setup_scaffolding!("bdk");

/// Lock a mutex even if a previous holder panicked.
///
/// uniffi turns panics into exceptions the caller can catch, so a poisoned mutex would otherwise
/// make every later call on the same object panic as well.
pub(crate) fn lock<T>(mutex: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
