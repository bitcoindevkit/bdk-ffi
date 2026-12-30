use crate::types::{Balance, ChainPosition, KeychainAndIndex};

use bdk_wallet::bitcoin::Amount as BdkAmount;
use bdk_wallet::{Balance as BdkBalance, KeychainKind};

#[test]
fn test_balance_debug_shows_each_amount() {
    let balance = Balance::from(BdkBalance {
        immature: BdkAmount::ZERO,
        trusted_pending: BdkAmount::from_sat(1_000),
        untrusted_pending: BdkAmount::ZERO,
        confirmed: BdkAmount::from_sat(50_000),
    });
    let debug = format!("{balance:?}");

    assert!(debug.starts_with("Balance { immature: "));
    assert!(debug.contains(&format!(
        "confirmed: Amount({:?})",
        BdkAmount::from_sat(50_000)
    )));
    assert!(debug.contains(&format!("total: Amount({:?})", BdkAmount::from_sat(51_000))));
}

#[test]
fn test_chain_position_debug_shows_variant_and_data() {
    let position = ChainPosition::Unconfirmed {
        timestamp: Some(1_700_000_000),
    };

    assert_eq!(
        format!("{position:?}"),
        "Unconfirmed { timestamp: Some(1700000000) }"
    );
}

#[test]
fn test_keychain_and_index_debug() {
    let keychain_and_index = KeychainAndIndex {
        keychain: KeychainKind::Internal,
        index: 7,
    };

    assert_eq!(
        format!("{keychain_and_index:?}"),
        "KeychainAndIndex { keychain: Internal, index: 7 }"
    );
}
