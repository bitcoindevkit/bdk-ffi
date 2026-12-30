use crate::bitcoin::{Amount, BlockHash, FeeRate, Network, NetworkKind};
use crate::descriptor::Descriptor;
use crate::error::{AddressError, CreateTxError, LoadWithPersistError};
use crate::signer::SignersContainer;
use crate::store::Persister;
use crate::tx_builder::{BumpFeeTxBuilder, TxBuilder};
use crate::types::{UnconfirmedTx, Update};
use crate::wallet::{CreateParams, LoadParams, Wallet};
use assert_matches::assert_matches;

use bdk_wallet::bitcoin::Amount as BdkAmount;
use bdk_wallet::bitcoin::Transaction as BdkTransaction;
use bdk_wallet::bitcoin::{absolute, transaction, TxOut as BdkTxOut};
use bdk_wallet::KeychainKind;

use std::sync::Arc;

const EXTERNAL_DESCRIPTOR: &str = "wpkh(tprv8ZgxMBicQKsPf2qfrEygW6fdYseJDDrVnDv26PH5BHdvSuG6ecCbHqLVof9yZcMoM31z9ur3tTYbSnr1WBqbGX97CbXcmp5H6qeMpyvx35B/84h/1h/1h/0/*)";
const BARE_EXTERNAL_DESCRIPTOR: &str = "pk(tprv8ZgxMBicQKsPf2qfrEygW6fdYseJDDrVnDv26PH5BHdvSuG6ecCbHqLVof9yZcMoM31z9ur3tTYbSnr1WBqbGX97CbXcmp5H6qeMpyvx35B/84h/1h/1h/0/*)";
const BARE_INTERNAL_DESCRIPTOR: &str = "pk(tprv8ZgxMBicQKsPf2qfrEygW6fdYseJDDrVnDv26PH5BHdvSuG6ecCbHqLVof9yZcMoM31z9ur3tTYbSnr1WBqbGX97CbXcmp5H6qeMpyvx35B/84h/1h/1h/1/*)";
const NO_WILDCARD_EXTERNAL_DESCRIPTOR: &str = "wpkh(tprv8ZgxMBicQKsPf2qfrEygW6fdYseJDDrVnDv26PH5BHdvSuG6ecCbHqLVof9yZcMoM31z9ur3tTYbSnr1WBqbGX97CbXcmp5H6qeMpyvx35B/84h/1h/1h/0/0)";
const NO_WILDCARD_INTERNAL_DESCRIPTOR: &str = "wpkh(tprv8ZgxMBicQKsPf2qfrEygW6fdYseJDDrVnDv26PH5BHdvSuG6ecCbHqLVof9yZcMoM31z9ur3tTYbSnr1WBqbGX97CbXcmp5H6qeMpyvx35B/84h/1h/1h/1/0)";
const INTERNAL_DESCRIPTOR: &str = "wpkh(tprv8ZgxMBicQKsPf2qfrEygW6fdYseJDDrVnDv26PH5BHdvSuG6ecCbHqLVof9yZcMoM31z9ur3tTYbSnr1WBqbGX97CbXcmp5H6qeMpyvx35B/84h/1h/1h/1/*)";
const TWO_PATH_DESCRIPTOR: &str = "wpkh([9a6a2580/84'/1'/0']tpubDDnGNapGEY6AZAdQbfRJgMg9fvz8pUBrLwvyvUqEgcUfgzM6zc2eVK4vY9x9L5FJWdX8WumXuLEDV5zDZnTfbn87vLe9XceCFwTu9so9Kks/<0;1>/*)";
const EXPECTED_FIRST_ADDRESS: &str = "tb1qhjys9wxlfykmte7ftryptx975uqgd6kcm6a7z4";

fn external_descriptor() -> Arc<Descriptor> {
    Arc::new(Descriptor::new(EXTERNAL_DESCRIPTOR.to_string(), NetworkKind::Test).unwrap())
}

fn internal_descriptor() -> Arc<Descriptor> {
    Arc::new(Descriptor::new(INTERNAL_DESCRIPTOR.to_string(), NetworkKind::Test).unwrap())
}

fn two_path_descriptor() -> Arc<Descriptor> {
    Arc::new(Descriptor::new(TWO_PATH_DESCRIPTOR.to_string(), NetworkKind::Test).unwrap())
}

fn custom_genesis_hash() -> Arc<BlockHash> {
    Arc::new(
        BlockHash::from_string(
            "0000000000000000000000000000000000000000000000000000000000000000".to_string(),
        )
        .unwrap(),
    )
}

fn build_wallet() -> Wallet {
    Wallet::new(
        external_descriptor(),
        internal_descriptor(),
        Network::Signet,
        Arc::new(Persister::new_in_memory().unwrap()),
        25,
    )
    .unwrap()
}

fn build_wallet_from(external: &str, internal: &str) -> Wallet {
    Wallet::new(
        Arc::new(Descriptor::new(external.to_string(), NetworkKind::Test).unwrap()),
        Arc::new(Descriptor::new(internal.to_string(), NetworkKind::Test).unwrap()),
        Network::Signet,
        Arc::new(Persister::new_in_memory().unwrap()),
        25,
    )
    .unwrap()
}

fn funded_wallet() -> Wallet {
    let wallet = Wallet::new(
        external_descriptor(),
        internal_descriptor(),
        Network::Regtest,
        Arc::new(Persister::new_in_memory().unwrap()),
        25,
    )
    .unwrap();

    let address = wallet
        .reveal_next_address(KeychainKind::External)
        .unwrap()
        .address;
    let funding_tx = BdkTransaction {
        version: transaction::Version::ONE,
        lock_time: absolute::LockTime::ZERO,
        input: vec![],
        output: vec![BdkTxOut {
            value: BdkAmount::from_sat(76_000),
            script_pubkey: address.script_pubkey().0.clone(),
        }],
    };
    let txid = funding_tx.compute_txid();
    let mut update = bdk_wallet::Update::default();
    update.last_active_indices.insert(KeychainKind::External, 0);
    update.tx_update.txs.push(Arc::new(funding_tx));
    update.tx_update.seen_ats.insert((txid, 1));

    wallet.apply_update(Arc::new(Update(update))).unwrap();

    wallet
}

#[test]
fn test_finalize_input_outcome_is_finalized() {
    use crate::error::MiniscriptError;
    use crate::types::FinalizeInputOutcome;

    assert!(FinalizeInputOutcome::Finalized.is_finalized());
    assert!(FinalizeInputOutcome::AlreadyFinalized.is_finalized());
    assert!(!FinalizeInputOutcome::MissingDescriptor.is_finalized());
    assert!(!FinalizeInputOutcome::CouldNotSatisfy {
        error: MiniscriptError::CouldNotSatisfy,
    }
    .is_finalized());
}

#[test]
fn test_try_finalize_psbt_signed_and_already_finalized() {
    use crate::types::{FinalizeInputOutcome, SignOptions};
    let wallet = Arc::new(funded_wallet());
    let script = wallet
        .next_unused_address(KeychainKind::External)
        .unwrap()
        .address
        .script_pubkey();
    let psbt = TxBuilder::new()
        .add_recipient(&script, Arc::new(Amount::from_sat(10_000)))
        .finish(&wallet)
        .unwrap();
    wallet
        .sign(
            Arc::clone(&psbt),
            Some(SignOptions {
                trust_witness_utxo: false,
                assume_height: None,
                allow_all_sighashes: false,
                try_finalize: false,
                sign_with_tap_internal_key: true,
                allow_grinding: true,
            }),
        )
        .unwrap();
    let outputs_before = psbt.0.lock().unwrap().outputs.clone();
    let outcome = wallet.try_finalize_psbt(Arc::clone(&psbt)).unwrap();
    assert!(outcome.is_finalized);
    assert_eq!(outcome.outcomes.len(), 1);
    assert!(matches!(
        outcome.outcomes[&0],
        FinalizeInputOutcome::Finalized
    ));
    assert!(!psbt.extract_tx().unwrap().input()[0].witness.is_empty());
    assert_eq!(psbt.0.lock().unwrap().outputs, outputs_before);
    let outcome = wallet.try_finalize_psbt(psbt).unwrap();
    assert!(outcome.is_finalized);
    assert!(matches!(
        outcome.outcomes[&0],
        FinalizeInputOutcome::AlreadyFinalized
    ));
}

#[test]
fn test_try_finalize_psbt_reports_each_input_failure() {
    use crate::types::FinalizeInputOutcome;
    let wallet = build_wallet();
    let script = wallet
        .reveal_next_address(KeychainKind::External)
        .unwrap()
        .address
        .script_pubkey();
    let tx = BdkTransaction {
        version: transaction::Version::TWO,
        lock_time: absolute::LockTime::ZERO,
        input: vec![bdk_wallet::bitcoin::TxIn::default(); 2],
        output: vec![],
    };
    let mut raw = bdk_wallet::bitcoin::psbt::Psbt::from_unsigned_tx(tx).unwrap();
    raw.inputs[0].witness_utxo = Some(BdkTxOut {
        value: BdkAmount::from_sat(10_000),
        script_pubkey: script.0.clone(),
    });
    let psbt = Arc::new(crate::bitcoin::Psbt::from(raw.clone()));
    let outcome = wallet.try_finalize_psbt(Arc::clone(&psbt)).unwrap();
    assert!(!outcome.is_finalized);
    assert_eq!(outcome.outcomes.len(), 2);
    assert!(matches!(
        outcome.outcomes[&0],
        FinalizeInputOutcome::CouldNotSatisfy { .. }
    ));
    assert!(matches!(
        outcome.outcomes[&1],
        FinalizeInputOutcome::MissingDescriptor
    ));
    assert_eq!(*psbt.0.lock().unwrap(), raw);
}

#[test]
fn test_try_finalize_psbt_preserves_malformed_input_index() {
    let wallet = build_wallet();
    let tx = BdkTransaction {
        version: transaction::Version::TWO,
        lock_time: absolute::LockTime::ZERO,
        input: vec![bdk_wallet::bitcoin::TxIn::default(); 2],
        output: vec![],
    };
    let mut raw = bdk_wallet::bitcoin::psbt::Psbt::from_unsigned_tx(tx).unwrap();
    raw.inputs.pop();
    let psbt = Arc::new(crate::bitcoin::Psbt::from(raw));
    assert!(matches!(
        wallet.try_finalize_psbt(psbt),
        Err(crate::error::FinalizePsbtError::InputIndexOutOfBounds { index: 1, len: 1 })
    ));
}

#[test]
fn test_tx_builder_invalid_current_height_returns_error() {
    let wallet = Arc::new(funded_wallet());
    let recipient_script = wallet
        .next_unused_address(KeychainKind::External)
        .unwrap()
        .address
        .script_pubkey();

    let result = TxBuilder::new()
        .add_recipient(&recipient_script, Arc::new(Amount::from_sat(10_000)))
        .current_height(500_000_000)
        .finish(&wallet);

    assert!(matches!(
        result,
        Err(CreateTxError::LockTimeConversionError)
    ));
}

#[test]
fn test_bump_fee_tx_builder_invalid_current_height_returns_error() {
    let wallet = Arc::new(funded_wallet());
    let recipient_script = wallet
        .next_unused_address(KeychainKind::External)
        .unwrap()
        .address
        .script_pubkey();
    let psbt = TxBuilder::new()
        .add_recipient(&recipient_script, Arc::new(Amount::from_sat(10_000)))
        .finish(&wallet)
        .unwrap();
    // The original transaction must be signed
    assert!(wallet.sign(psbt.clone(), None).unwrap());
    let original_tx = psbt.extract_tx().unwrap();

    assert!(original_tx.is_explicitly_rbf());

    let txid = original_tx.compute_txid();
    wallet.apply_unconfirmed_txs(vec![UnconfirmedTx {
        tx: original_tx,
        last_seen: 2,
    }]);

    let result = BumpFeeTxBuilder::new(txid, Arc::new(FeeRate::from_sat_per_vb(2).unwrap()))
        .current_height(500_000_000)
        .finish(&wallet);

    assert!(matches!(
        result,
        Err(CreateTxError::LockTimeConversionError)
    ));
}

#[test]
fn test_create_wallet_with_params_sets_custom_genesis_hash() {
    let genesis_hash = custom_genesis_hash();
    let params = CreateParams {
        genesis_hash: Some(Arc::clone(&genesis_hash)),
        lookahead: 25,
        use_spk_cache: true,
    };

    let wallet = Wallet::create_with_params(
        external_descriptor(),
        internal_descriptor(),
        Network::Signet,
        Arc::new(Persister::new_in_memory().unwrap()),
        params,
    )
    .unwrap();

    assert_eq!(wallet.network(), Network::Signet);
    assert_eq!(wallet.latest_checkpoint().hash, genesis_hash);
}

#[test]
fn test_load_wallet_with_params_checks_network_and_genesis_hash() {
    let persister = Arc::new(Persister::new_in_memory().unwrap());
    let genesis_hash = custom_genesis_hash();
    let create_params = CreateParams {
        genesis_hash: Some(Arc::clone(&genesis_hash)),
        lookahead: 25,
        use_spk_cache: true,
    };

    Wallet::create_with_params(
        external_descriptor(),
        internal_descriptor(),
        Network::Signet,
        Arc::clone(&persister),
        create_params,
    )
    .unwrap();

    let load_params = LoadParams {
        check_network: Some(Network::Signet),
        check_genesis_hash: Some(Arc::clone(&genesis_hash)),
        lookahead: 25,
        use_spk_cache: true,
    };
    let wallet = Wallet::load_with_params(
        external_descriptor(),
        internal_descriptor(),
        Arc::clone(&persister),
        load_params,
    )
    .unwrap();

    assert_eq!(wallet.network(), Network::Signet);
    assert_eq!(wallet.latest_checkpoint().hash, genesis_hash);

    let mismatched_params = LoadParams {
        check_network: Some(Network::Bitcoin),
        check_genesis_hash: Some(custom_genesis_hash()),
        lookahead: 25,
        use_spk_cache: true,
    };
    let error = match Wallet::load_with_params(
        external_descriptor(),
        internal_descriptor(),
        persister,
        mismatched_params,
    ) {
        Ok(_) => panic!("loading with mismatched network should fail"),
        Err(error) => error,
    };

    match error {
        LoadWithPersistError::InvalidChangeSet { error_message } => {
            assert!(error_message.contains("Network mismatch"));
        }
        error => panic!("expected InvalidChangeSet error, got {:?}", error),
    }
}

#[test]
fn test_create_wallet() {
    let wallet = build_wallet();

    assert_eq!(wallet.network(), Network::Signet);
    assert_eq!(wallet.balance().total.to_sat(), 0u64);
    assert!(wallet.list_unspent().is_empty());
    assert_eq!(wallet.derivation_index(KeychainKind::External), None);
    assert_eq!(wallet.next_derivation_index(KeychainKind::External), 0);
}

#[test]
fn test_keychains() {
    let wallet = build_wallet();

    let keychains = wallet.keychains();

    assert_eq!(keychains.len(), 2);

    let external = keychains
        .iter()
        .find(|keychain| keychain.keychain == KeychainKind::External)
        .unwrap();
    let internal = keychains
        .iter()
        .find(|keychain| keychain.keychain == KeychainKind::Internal)
        .unwrap();
    let external_public_descriptor = external.public_descriptor.to_string();
    let internal_public_descriptor = internal.public_descriptor.to_string();

    assert_eq!(
        external_public_descriptor,
        wallet.public_descriptor(KeychainKind::External)
    );
    assert_eq!(
        internal_public_descriptor,
        wallet.public_descriptor(KeychainKind::Internal)
    );
    assert!(external.public_descriptor.has_wildcard());
    assert!(internal.public_descriptor.has_wildcard());
    assert!(!external_public_descriptor.contains("tprv"));
    assert!(!internal_public_descriptor.contains("tprv"));
}

#[test]
fn test_reveal_next_address() {
    let wallet = build_wallet();

    let address_info = wallet.reveal_next_address(KeychainKind::External).unwrap();

    assert_eq!(address_info.index, 0);
    assert_eq!(address_info.keychain, KeychainKind::External);
    assert_eq!(address_info.address.to_string(), EXPECTED_FIRST_ADDRESS);
}

#[test]
fn test_peek_address() {
    let wallet = build_wallet();

    let address_info = wallet.peek_address(KeychainKind::External, 0).unwrap();

    assert_eq!(address_info.index, 0);
    assert_eq!(address_info.keychain, KeychainKind::External);
    assert_eq!(address_info.address.to_string(), EXPECTED_FIRST_ADDRESS);
}

#[test]
fn test_peek_address_at_max_index() {
    let wallet = build_wallet();

    let address_info = wallet
        .peek_address(KeychainKind::External, 2147483647)
        .unwrap();

    assert_eq!(address_info.index, 2147483647);
}

#[test]
fn test_peek_address_above_max_index_returns_error() {
    let wallet = build_wallet();

    assert_matches!(
        wallet.peek_address(KeychainKind::External, 2147483648),
        Err(AddressError::IndexOutOfBounds { index: 2147483648 })
    );
}

#[test]
fn test_peek_address_non_wildcard_descriptor_ignores_index() {
    let wallet = build_wallet_from(
        NO_WILDCARD_EXTERNAL_DESCRIPTOR,
        NO_WILDCARD_INTERNAL_DESCRIPTOR,
    );

    let first = wallet.peek_address(KeychainKind::External, 0).unwrap();
    let out_of_range = wallet
        .peek_address(KeychainKind::External, u32::MAX)
        .unwrap();

    assert_eq!(out_of_range.index, 0);
    assert_eq!(first.address.to_string(), out_of_range.address.to_string());
}

#[test]
fn test_peek_address_bare_descriptor_returns_error() {
    let wallet = build_wallet_from(BARE_EXTERNAL_DESCRIPTOR, BARE_INTERNAL_DESCRIPTOR);

    assert_matches!(
        wallet.peek_address(KeychainKind::External, 0),
        Err(AddressError::BareDescriptorAddr)
    );
}

#[test]
fn test_reveal_next_address_bare_descriptor_returns_error() {
    let wallet = build_wallet_from(BARE_EXTERNAL_DESCRIPTOR, BARE_INTERNAL_DESCRIPTOR);

    assert_matches!(
        wallet.reveal_next_address(KeychainKind::External),
        Err(AddressError::BareDescriptorAddr)
    );
}

#[test]
fn test_next_unused_address_bare_descriptor_returns_error() {
    let wallet = build_wallet_from(BARE_EXTERNAL_DESCRIPTOR, BARE_INTERNAL_DESCRIPTOR);

    assert_matches!(
        wallet.next_unused_address(KeychainKind::External),
        Err(AddressError::BareDescriptorAddr)
    );
}

#[test]
fn test_reveal_addresses_to_bare_descriptor_returns_error() {
    let wallet = build_wallet_from(BARE_EXTERNAL_DESCRIPTOR, BARE_INTERNAL_DESCRIPTOR);

    assert_matches!(
        wallet.reveal_addresses_to(KeychainKind::External, 3),
        Err(AddressError::BareDescriptorAddr)
    );
}

#[test]
fn test_list_unused_addresses_bare_descriptor_returns_error() {
    let wallet = build_wallet_from(BARE_EXTERNAL_DESCRIPTOR, BARE_INTERNAL_DESCRIPTOR);

    assert_matches!(
        wallet.list_unused_addresses(KeychainKind::External),
        Err(AddressError::BareDescriptorAddr)
    );
}

#[test]
fn test_signers_container_from_descriptor() {
    let secret_descriptor = external_descriptor();
    let public_descriptor = secret_descriptor.as_public();
    let secret_signers = SignersContainer::from_descriptor(Arc::clone(&secret_descriptor));
    let public_signers = SignersContainer::from_descriptor(Arc::clone(&public_descriptor));

    assert_eq!(public_descriptor.to_string(), secret_descriptor.to_string());
    assert_eq!(
        public_descriptor.to_string_with_secret(),
        secret_descriptor.to_string()
    );
    assert!(!secret_signers.is_empty());
    assert_eq!(secret_signers.len(), 1);
    assert!(public_signers.is_empty());
    assert_eq!(public_signers.len(), 0);
}

#[test]
fn test_sign_with_signers() {
    let wallet = Arc::new(funded_wallet());
    let recipient_script = wallet
        .next_unused_address(KeychainKind::External)
        .unwrap()
        .address
        .script_pubkey();
    let psbt = TxBuilder::new()
        .add_recipient(&recipient_script, Arc::new(Amount::from_sat(10_000)))
        .finish(&wallet)
        .unwrap();
    let signers = vec![Arc::new(SignersContainer::from_descriptor(
        external_descriptor(),
    ))];

    let finalized = wallet
        .sign_with_signers(Arc::clone(&psbt), signers, None)
        .unwrap();
    let signed_tx = psbt.extract_tx().unwrap();

    assert!(finalized);
    assert!(!signed_tx.input()[0].witness.is_empty());
}

#[test]
fn test_sign_with_signers_for_public_wallet() {
    let external_signer_descriptor = external_descriptor();
    let external_public_descriptor = external_signer_descriptor.as_public();
    let internal_public_descriptor = internal_descriptor().as_public();
    let wallet = Arc::new(
        Wallet::new(
            Arc::clone(&external_public_descriptor),
            internal_public_descriptor,
            Network::Regtest,
            Arc::new(Persister::new_in_memory().unwrap()),
            25,
        )
        .unwrap(),
    );

    let address = wallet
        .reveal_next_address(KeychainKind::External)
        .unwrap()
        .address;
    let funding_tx = BdkTransaction {
        version: transaction::Version::ONE,
        lock_time: absolute::LockTime::ZERO,
        input: vec![],
        output: vec![BdkTxOut {
            value: BdkAmount::from_sat(76_000),
            script_pubkey: address.script_pubkey().0.clone(),
        }],
    };
    let txid = funding_tx.compute_txid();
    let mut update = bdk_wallet::Update::default();
    update.last_active_indices.insert(KeychainKind::External, 0);
    update.tx_update.txs.push(Arc::new(funding_tx));
    update.tx_update.seen_ats.insert((txid, 1));
    wallet.apply_update(Arc::new(Update(update))).unwrap();

    let recipient_script = wallet
        .next_unused_address(KeychainKind::External)
        .unwrap()
        .address
        .script_pubkey();
    let psbt = TxBuilder::new()
        .add_recipient(&recipient_script, Arc::new(Amount::from_sat(10_000)))
        .finish(&wallet)
        .unwrap();
    let signers = vec![Arc::new(SignersContainer::from_descriptor_with_context(
        external_signer_descriptor,
        external_public_descriptor,
    ))];

    let finalized = wallet
        .sign_with_signers(Arc::clone(&psbt), signers, None)
        .unwrap();
    let signed_tx = psbt.extract_tx().unwrap();

    assert!(finalized);
    assert!(!signed_tx.input()[0].witness.is_empty());
}

#[test]
fn test_create_single_wallet() {
    let wallet = Wallet::create_single(
        external_descriptor(),
        Network::Signet,
        Arc::new(Persister::new_in_memory().unwrap()),
        25,
    )
    .unwrap();

    assert_eq!(wallet.derivation_index(KeychainKind::External), None);

    let keychains = wallet.keychains();

    assert_eq!(keychains.len(), 1);
    assert_eq!(keychains[0].keychain, KeychainKind::External);
    let public_descriptor = keychains[0].public_descriptor.to_string();
    assert_eq!(
        public_descriptor,
        wallet.public_descriptor(KeychainKind::External)
    );
    assert!(keychains[0].public_descriptor.has_wildcard());
    assert!(!public_descriptor.contains("tprv"));

    let address_info = wallet.reveal_next_address(KeychainKind::External).unwrap();

    assert_eq!(address_info.index, 0);
    assert_eq!(address_info.keychain, KeychainKind::External);
    assert_eq!(address_info.address.to_string(), EXPECTED_FIRST_ADDRESS);
    assert_eq!(wallet.derivation_index(KeychainKind::External), Some(0));
    assert_eq!(wallet.next_derivation_index(KeychainKind::External), 1);
}

#[test]
fn test_create_two_path_wallet() {
    let wallet = Wallet::create_from_two_path_descriptor(
        two_path_descriptor(),
        Network::Signet,
        Arc::new(Persister::new_in_memory().unwrap()),
        25,
    )
    .unwrap();

    assert_eq!(wallet.derivation_index(KeychainKind::External), None);
    assert_eq!(wallet.derivation_index(KeychainKind::Internal), None);

    let external_address = wallet.reveal_next_address(KeychainKind::External).unwrap();
    let internal_address = wallet.reveal_next_address(KeychainKind::Internal).unwrap();

    assert_eq!(external_address.index, 0);
    assert_eq!(external_address.keychain, KeychainKind::External);
    assert_eq!(internal_address.index, 0);
    assert_eq!(internal_address.keychain, KeychainKind::Internal);
    assert_ne!(
        external_address.address.to_string(),
        internal_address.address.to_string()
    );
    assert_eq!(wallet.derivation_index(KeychainKind::External), Some(0));
    assert_eq!(wallet.derivation_index(KeychainKind::Internal), Some(0));
}

#[test]
fn test_load_from_two_path_descriptor() {
    let persister = Arc::new(Persister::new_in_memory().unwrap());
    let wallet = Wallet::create_from_two_path_descriptor(
        two_path_descriptor(),
        Network::Signet,
        Arc::clone(&persister),
        25,
    )
    .unwrap();

    wallet.reveal_next_address(KeychainKind::External).unwrap();
    wallet.reveal_next_address(KeychainKind::Internal).unwrap();
    assert!(wallet.persist(Arc::clone(&persister)).unwrap());

    let loaded_wallet =
        Wallet::load_from_two_path_descriptor(two_path_descriptor(), Arc::clone(&persister), 25)
            .unwrap();

    assert_eq!(loaded_wallet.network(), Network::Signet);
    assert_eq!(
        loaded_wallet.derivation_index(KeychainKind::External),
        Some(0)
    );
    assert_eq!(
        loaded_wallet.derivation_index(KeychainKind::Internal),
        Some(0)
    );
    assert_eq!(
        loaded_wallet.next_derivation_index(KeychainKind::External),
        1
    );
    assert_eq!(
        loaded_wallet.next_derivation_index(KeychainKind::Internal),
        1
    );
}

#[test]
fn test_load_from_two_path_descriptor_with_params() {
    let persister = Arc::new(Persister::new_in_memory().unwrap());
    Wallet::create_from_two_path_descriptor(
        two_path_descriptor(),
        Network::Signet,
        Arc::clone(&persister),
        25,
    )
    .unwrap();

    let params = LoadParams {
        check_network: Some(Network::Bitcoin),
        check_genesis_hash: None,
        lookahead: 25,
        use_spk_cache: false,
    };
    let error = match Wallet::load_from_two_path_descriptor_with_params(
        two_path_descriptor(),
        persister,
        params,
    ) {
        Ok(_) => panic!("loading with mismatched network should fail"),
        Err(error) => error,
    };

    match error {
        LoadWithPersistError::InvalidChangeSet { error_message } => {
            assert!(error_message.contains("Network mismatch"));
        }
        error => panic!("expected InvalidChangeSet error, got {:?}", error),
    }
}

#[test]
fn test_add_data_creates_one_op_return_output_per_call() {
    let wallet = Arc::new(funded_wallet());
    let recipient_script = wallet
        .next_unused_address(KeychainKind::External)
        .unwrap()
        .address
        .script_pubkey();

    let psbt = TxBuilder::new()
        .add_recipient(&recipient_script, Arc::new(Amount::from_sat(10_000)))
        .add_data(vec![0x01])
        .add_data(vec![0x02])
        .finish(&wallet)
        .unwrap();

    let locked = psbt.0.lock().unwrap();
    let op_returns: Vec<_> = locked
        .unsigned_tx
        .output
        .iter()
        .filter(|txout| txout.script_pubkey.is_op_return())
        .collect();

    assert!(op_returns.iter().all(|o| o.value == BdkAmount::ZERO));

    let mut payloads: Vec<String> = op_returns
        .iter()
        .map(|o| o.script_pubkey.to_hex_string())
        .collect();
    payloads.sort();

    assert_eq!(payloads, ["6a0101", "6a0102"]);
}

#[test]
fn test_add_data_with_empty_payload_creates_an_op_return_output() {
    let wallet = Arc::new(funded_wallet());
    let recipient_script = wallet
        .next_unused_address(KeychainKind::External)
        .unwrap()
        .address
        .script_pubkey();

    let psbt = TxBuilder::new()
        .add_recipient(&recipient_script, Arc::new(Amount::from_sat(10_000)))
        .add_data(vec![])
        .finish(&wallet)
        .unwrap();

    let locked = psbt.0.lock().unwrap();
    let payloads: Vec<String> = locked
        .unsigned_tx
        .output
        .iter()
        .filter(|txout| txout.script_pubkey.is_op_return())
        .map(|txout| txout.script_pubkey.to_hex_string())
        .collect();

    assert_eq!(payloads, ["6a00"]);
}

#[test]
fn test_inspect_wallet_update_before_applying() {
    use bdk_wallet::bitcoin::{hashes::Hash, BlockHash as BdkBlockHash, OutPoint as BdkOutPoint};
    use bdk_wallet::chain::{BlockId, CheckPoint, ConfirmationBlockTime};

    let wallet = build_wallet();
    let genesis = wallet.latest_checkpoint();
    let block = BlockId {
        height: 5,
        hash: BdkBlockHash::from_byte_array([1; 32]),
    };
    let tip = BlockId {
        height: 11,
        hash: BdkBlockHash::from_byte_array([2; 32]),
    };
    let chain = CheckPoint::new(genesis.clone().into())
        .push(block)
        .unwrap()
        .push(tip)
        .unwrap();
    let address = wallet.peek_address(KeychainKind::External, 3).address;
    let output = BdkTxOut {
        value: BdkAmount::from_sat(42_000),
        script_pubkey: address.script_pubkey().0.clone(),
    };
    let transaction = BdkTransaction {
        version: transaction::Version::ONE,
        lock_time: absolute::LockTime::ZERO,
        input: vec![],
        output: vec![output.clone()],
    };
    let txid = transaction.compute_txid();
    let floating_outpoint = BdkOutPoint::null();
    let anchor = ConfirmationBlockTime {
        block_id: block,
        confirmation_time: 20,
    };

    let mut update = bdk_wallet::Update {
        chain: Some(chain),
        last_active_indices: [(KeychainKind::External, 3)].into(),
        ..Default::default()
    };
    update.tx_update.txs.push(Arc::new(transaction));
    update.tx_update.txouts.insert(floating_outpoint, output);
    update.tx_update.anchors.insert((anchor, txid));
    update.tx_update.seen_ats.extend([(txid, 1), (txid, 2)]);
    update.tx_update.evicted_ats.extend([(txid, 3), (txid, 4)]);
    let update = Arc::new(Update(update));

    let chain = update.chain().unwrap();
    assert_eq!(chain.block_id(), tip.into());
    let previous = chain.prev().unwrap();
    assert_eq!(previous.block_id(), block.into());
    let first = previous.prev().unwrap();
    assert_eq!(first.block_id(), genesis);
    assert!(first.prev().is_none());
    assert_eq!(
        update.last_active_indices(),
        [(KeychainKind::External, 3)].into()
    );

    let tx_update = Arc::clone(&update).tx_update();
    assert!(!tx_update.is_empty());
    let txs = tx_update.txs();
    assert_eq!(txs.len(), 1);
    assert_eq!(txs[0].compute_txid().0, txid);
    let txouts = tx_update.txouts();
    assert_eq!(txouts.len(), 1);
    let (outpoint, output) = txouts.iter().next().unwrap();
    assert_eq!(BdkOutPoint::from(outpoint.outpoint()), floating_outpoint);
    assert_eq!(output.value.to_sat(), 42_000);
    assert_eq!(output.script_pubkey.0, address.script_pubkey().0);
    let anchors = tx_update.anchors();
    assert_eq!(anchors.len(), 1);
    assert_eq!(anchors[0].txid.0, txid);
    assert_eq!(anchors[0].confirmation_block_time, anchor.into());

    for (observations, expected) in [
        (tx_update.seen_ats(), [1, 2]),
        (tx_update.evicted_ats(), [3, 4]),
    ] {
        assert!(observations
            .iter()
            .all(|observation| observation.txid.0 == txid));
        let mut timestamps: Vec<_> = observations
            .iter()
            .map(|observation| observation.timestamp)
            .collect();
        timestamps.sort_unstable();
        assert_eq!(timestamps, expected);
    }

    let txid = txs[0].compute_txid();
    assert!(wallet.get_tx(Arc::clone(&txid)).unwrap().is_none());
    wallet.apply_update(update).unwrap();
    assert_eq!(wallet.latest_checkpoint(), tip.into());
    assert!(wallet.get_tx(txid).unwrap().is_some());
    assert_eq!(tx_update.txs().len(), 1);
}

#[test]
fn test_inspect_empty_wallet_update() {
    let update = Arc::new(Update(bdk_wallet::Update::default()));
    assert!(update.chain().is_none());
    assert!(update.last_active_indices().is_empty());
    let tx_update = update.tx_update();
    assert!(tx_update.is_empty());
    assert!(tx_update.txs().is_empty());
    assert!(tx_update.txouts().is_empty());
    assert!(tx_update.anchors().is_empty());
    assert!(tx_update.seen_ats().is_empty());
    assert!(tx_update.evicted_ats().is_empty());
}
