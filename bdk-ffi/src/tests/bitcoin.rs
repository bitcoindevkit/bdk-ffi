use crate::bitcoin::{
    Address, AddressData, ControlBlock, FeeRate, Input, Key, Network, NetworkKind, ProprietaryKey,
    Psbt, Script, TapScriptEntry, Transaction,
};
use crate::descriptor::Descriptor;
use crate::error::{AddForeignUtxoError, PsbtSignError, TransactionError};
use bdk_electrum::bdk_core::bitcoin::hex::DisplayHex;
use bdk_wallet::bitcoin::psbt::Input as BdkInput;
use std::collections::HashMap;
use std::convert::TryFrom;
use std::sync::Arc;

#[test]
fn maximum_fee_rate_converts_and_displays_without_overflow() {
    let fee_rate = FeeRate::from_sat_per_kwu(u64::MAX);

    assert_eq!(fee_rate.to_sat_per_vb_ceil(), u64::MAX / 250 + 1);
    assert_eq!(fee_rate.to_string(), "73786976294838207.00 sat/vbyte");
}

#[test]
fn test_is_valid_for_network() {
    // ====Docs tests====
    // https://docs.rs/bitcoin/0.29.2/src/bitcoin/util/address.rs.html#798-802

    let docs_address_testnet_str = "2N83imGV3gPwBzKJQvWJ7cRUY2SpUyU6A5e";
    let docs_address_testnet =
        Address::new(docs_address_testnet_str.to_string(), Network::Testnet).unwrap();
    assert!(
        docs_address_testnet.is_valid_for_network(Network::Testnet),
        "Address should be valid for Testnet"
    );
    assert!(
        docs_address_testnet.is_valid_for_network(Network::Signet),
        "Address should be valid for Signet"
    );
    assert!(
        docs_address_testnet.is_valid_for_network(Network::Regtest),
        "Address should be valid for Regtest"
    );

    let docs_address_mainnet_str = "32iVBEu4dxkUQk9dJbZUiBiQdmypcEyJRf";
    let docs_address_mainnet =
        Address::new(docs_address_mainnet_str.to_string(), Network::Bitcoin).unwrap();
    assert!(
        docs_address_mainnet.is_valid_for_network(Network::Bitcoin),
        "Address should be valid for Bitcoin"
    );

    // ====Bech32====

    //     | Network         | Prefix  | Address Type |
    //     |-----------------|---------|--------------|
    //     | Bitcoin Mainnet | `bc1`   | Bech32       |
    //     | Bitcoin Testnet | `tb1`   | Bech32       |
    //     | Bitcoin Signet  | `tb1`   | Bech32       |
    //     | Bitcoin Regtest | `bcrt1` | Bech32       |

    // Bech32 - Bitcoin
    // Valid for:
    // - Bitcoin
    // Not valid for:
    // - Testnet
    // - Signet
    // - Regtest
    let bitcoin_mainnet_bech32_address_str = "bc1qxhmdufsvnuaaaer4ynz88fspdsxq2h9e9cetdj";
    let bitcoin_mainnet_bech32_address = Address::new(
        bitcoin_mainnet_bech32_address_str.to_string(),
        Network::Bitcoin,
    )
    .unwrap();
    assert!(
        bitcoin_mainnet_bech32_address.is_valid_for_network(Network::Bitcoin),
        "Address should be valid for Bitcoin"
    );
    assert!(
        !bitcoin_mainnet_bech32_address.is_valid_for_network(Network::Testnet),
        "Address should not be valid for Testnet"
    );
    assert!(
        !bitcoin_mainnet_bech32_address.is_valid_for_network(Network::Signet),
        "Address should not be valid for Signet"
    );
    assert!(
        !bitcoin_mainnet_bech32_address.is_valid_for_network(Network::Regtest),
        "Address should not be valid for Regtest"
    );

    // Bech32 - Testnet
    // Valid for:
    // - Testnet
    // - Regtest
    // Not valid for:
    // - Bitcoin
    // - Regtest
    let bitcoin_testnet_bech32_address_str =
        "tb1p4nel7wkc34raczk8c4jwk5cf9d47u2284rxn98rsjrs4w3p2sheqvjmfdh";
    let bitcoin_testnet_bech32_address = Address::new(
        bitcoin_testnet_bech32_address_str.to_string(),
        Network::Testnet,
    )
    .unwrap();
    assert!(
        !bitcoin_testnet_bech32_address.is_valid_for_network(Network::Bitcoin),
        "Address should not be valid for Bitcoin"
    );
    assert!(
        bitcoin_testnet_bech32_address.is_valid_for_network(Network::Testnet),
        "Address should be valid for Testnet"
    );
    assert!(
        bitcoin_testnet_bech32_address.is_valid_for_network(Network::Signet),
        "Address should be valid for Signet"
    );
    assert!(
        !bitcoin_testnet_bech32_address.is_valid_for_network(Network::Regtest),
        "Address should not not be valid for Regtest"
    );

    // Bech32 - Signet
    // Valid for:
    // - Signet
    // - Testnet
    // Not valid for:
    // - Bitcoin
    // - Regtest
    let bitcoin_signet_bech32_address_str =
        "tb1pwzv7fv35yl7ypwj8w7al2t8apd6yf4568cs772qjwper74xqc99sk8x7tk";
    let bitcoin_signet_bech32_address = Address::new(
        bitcoin_signet_bech32_address_str.to_string(),
        Network::Signet,
    )
    .unwrap();
    assert!(
        !bitcoin_signet_bech32_address.is_valid_for_network(Network::Bitcoin),
        "Address should not be valid for Bitcoin"
    );
    assert!(
        bitcoin_signet_bech32_address.is_valid_for_network(Network::Testnet),
        "Address should be valid for Testnet"
    );
    assert!(
        bitcoin_signet_bech32_address.is_valid_for_network(Network::Signet),
        "Address should be valid for Signet"
    );
    assert!(
        !bitcoin_signet_bech32_address.is_valid_for_network(Network::Regtest),
        "Address should not not be valid for Regtest"
    );

    // Bech32 - Regtest
    // Valid for:
    // - Regtest
    // Not valid for:
    // - Bitcoin
    // - Testnet
    // - Signet
    let bitcoin_regtest_bech32_address_str = "bcrt1q39c0vrwpgfjkhasu5mfke9wnym45nydfwaeems";
    let bitcoin_regtest_bech32_address = Address::new(
        bitcoin_regtest_bech32_address_str.to_string(),
        Network::Regtest,
    )
    .unwrap();
    assert!(
        !bitcoin_regtest_bech32_address.is_valid_for_network(Network::Bitcoin),
        "Address should not be valid for Bitcoin"
    );
    assert!(
        !bitcoin_regtest_bech32_address.is_valid_for_network(Network::Testnet),
        "Address should not be valid for Testnet"
    );
    assert!(
        !bitcoin_regtest_bech32_address.is_valid_for_network(Network::Signet),
        "Address should not be valid for Signet"
    );
    assert!(
        bitcoin_regtest_bech32_address.is_valid_for_network(Network::Regtest),
        "Address should be valid for Regtest"
    );

    // ====P2PKH====

    //     | Network                            | Prefix for P2PKH | Prefix for P2SH |
    //     |------------------------------------|------------------|-----------------|
    //     | Bitcoin Mainnet                    | `1`              | `3`             |
    //     | Bitcoin Testnet, Regtest, Signet   | `m` or `n`       | `2`             |

    // P2PKH - Bitcoin
    // Valid for:
    // - Bitcoin
    // Not valid for:
    // - Testnet
    // - Regtest
    let bitcoin_mainnet_p2pkh_address_str = "1FfmbHfnpaZjKFvyi1okTjJJusN455paPH";
    let bitcoin_mainnet_p2pkh_address = Address::new(
        bitcoin_mainnet_p2pkh_address_str.to_string(),
        Network::Bitcoin,
    )
    .unwrap();
    assert!(
        bitcoin_mainnet_p2pkh_address.is_valid_for_network(Network::Bitcoin),
        "Address should be valid for Bitcoin"
    );
    assert!(
        !bitcoin_mainnet_p2pkh_address.is_valid_for_network(Network::Testnet),
        "Address should not be valid for Testnet"
    );
    assert!(
        !bitcoin_mainnet_p2pkh_address.is_valid_for_network(Network::Regtest),
        "Address should not be valid for Regtest"
    );

    // P2PKH - Testnet
    // Valid for:
    // - Testnet
    // - Regtest
    // Not valid for:
    // - Bitcoin
    let bitcoin_testnet_p2pkh_address_str = "mucFNhKMYoBQYUAEsrFVscQ1YaFQPekBpg";
    let bitcoin_testnet_p2pkh_address = Address::new(
        bitcoin_testnet_p2pkh_address_str.to_string(),
        Network::Testnet,
    )
    .unwrap();
    assert!(
        !bitcoin_testnet_p2pkh_address.is_valid_for_network(Network::Bitcoin),
        "Address should not be valid for Bitcoin"
    );
    assert!(
        bitcoin_testnet_p2pkh_address.is_valid_for_network(Network::Testnet),
        "Address should be valid for Testnet"
    );
    assert!(
        bitcoin_testnet_p2pkh_address.is_valid_for_network(Network::Regtest),
        "Address should be valid for Regtest"
    );

    // P2PKH - Regtest
    // Valid for:
    // - Testnet
    // - Regtest
    // Not valid for:
    // - Bitcoin
    let bitcoin_regtest_p2pkh_address_str = "msiGFK1PjCk8E6FXeoGkQPTscmcpyBdkgS";
    let bitcoin_regtest_p2pkh_address = Address::new(
        bitcoin_regtest_p2pkh_address_str.to_string(),
        Network::Regtest,
    )
    .unwrap();
    assert!(
        !bitcoin_regtest_p2pkh_address.is_valid_for_network(Network::Bitcoin),
        "Address should not be valid for Bitcoin"
    );
    assert!(
        bitcoin_regtest_p2pkh_address.is_valid_for_network(Network::Testnet),
        "Address should be valid for Testnet"
    );
    assert!(
        bitcoin_regtest_p2pkh_address.is_valid_for_network(Network::Regtest),
        "Address should be valid for Regtest"
    );

    // ====P2SH====

    //     | Network                            | Prefix for P2PKH | Prefix for P2SH |
    //     |------------------------------------|------------------|-----------------|
    //     | Bitcoin Mainnet                    | `1`              | `3`             |
    //     | Bitcoin Testnet, Regtest, Signet   | `m` or `n`       | `2`             |

    // P2SH - Bitcoin
    // Valid for:
    // - Bitcoin
    // Not valid for:
    // - Testnet
    // - Regtest
    let bitcoin_mainnet_p2sh_address_str = "3J98t1WpEZ73CNmQviecrnyiWrnqRhWNLy";
    let bitcoin_mainnet_p2sh_address = Address::new(
        bitcoin_mainnet_p2sh_address_str.to_string(),
        Network::Bitcoin,
    )
    .unwrap();
    assert!(
        bitcoin_mainnet_p2sh_address.is_valid_for_network(Network::Bitcoin),
        "Address should be valid for Bitcoin"
    );
    assert!(
        !bitcoin_mainnet_p2sh_address.is_valid_for_network(Network::Testnet),
        "Address should not be valid for Testnet"
    );
    assert!(
        !bitcoin_mainnet_p2sh_address.is_valid_for_network(Network::Regtest),
        "Address should not be valid for Regtest"
    );

    // P2SH - Testnet
    // Valid for:
    // - Testnet
    // - Regtest
    // Not valid for:
    // - Bitcoin
    let bitcoin_testnet_p2sh_address_str = "2NFUBBRcTJbYc1D4HSCbJhKZp6YCV4PQFpQ";
    let bitcoin_testnet_p2sh_address = Address::new(
        bitcoin_testnet_p2sh_address_str.to_string(),
        Network::Testnet,
    )
    .unwrap();
    assert!(
        !bitcoin_testnet_p2sh_address.is_valid_for_network(Network::Bitcoin),
        "Address should not be valid for Bitcoin"
    );
    assert!(
        bitcoin_testnet_p2sh_address.is_valid_for_network(Network::Testnet),
        "Address should be valid for Testnet"
    );
    assert!(
        bitcoin_testnet_p2sh_address.is_valid_for_network(Network::Regtest),
        "Address should be valid for Regtest"
    );

    // P2SH - Regtest
    // Valid for:
    // - Testnet
    // - Regtest
    // Not valid for:
    // - Bitcoin
    let bitcoin_regtest_p2sh_address_str = "2NEb8N5B9jhPUCBchz16BB7bkJk8VCZQjf3";
    let bitcoin_regtest_p2sh_address = Address::new(
        bitcoin_regtest_p2sh_address_str.to_string(),
        Network::Regtest,
    )
    .unwrap();
    assert!(
        !bitcoin_regtest_p2sh_address.is_valid_for_network(Network::Bitcoin),
        "Address should not be valid for Bitcoin"
    );
    assert!(
        bitcoin_regtest_p2sh_address.is_valid_for_network(Network::Testnet),
        "Address should be valid for Testnet"
    );
    assert!(
        bitcoin_regtest_p2sh_address.is_valid_for_network(Network::Regtest),
        "Address should be valid for Regtest"
    );
}

#[test]
fn test_to_address_data() {
    // P2PKH address
    let p2pkh = Address::new(
        "1BvBMSEYstWetqTFn5Au4m4GFg7xJaNVN2".to_string(),
        Network::Bitcoin,
    )
    .unwrap();
    let p2pkh_data = p2pkh.to_address_data();

    // P2SH address
    let p2sh = Address::new(
        "3J98t1WpEZ73CNmQviecrnyiWrnqRhWNLy".to_string(),
        Network::Bitcoin,
    )
    .unwrap();
    let p2sh_data = p2sh.to_address_data();

    // Segwit address (P2WPKH)
    let segwit = Address::new(
        "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4".to_string(),
        Network::Bitcoin,
    )
    .unwrap();
    let segwit_data = segwit.to_address_data();

    assert!(matches!(p2pkh_data, AddressData::P2pkh { .. }));
    assert!(matches!(p2sh_data, AddressData::P2sh { .. }));
    assert!(matches!(segwit_data, AddressData::Segwit { .. }));
}

#[test]
fn test_transaction_new_rejects_trailing_bytes() {
    let transaction = bdk_wallet::bitcoin::Transaction {
        version: bdk_wallet::bitcoin::transaction::Version::TWO,
        lock_time: bdk_wallet::bitcoin::absolute::LockTime::ZERO,
        input: vec![bdk_wallet::bitcoin::TxIn::default()],
        output: vec![bdk_wallet::bitcoin::TxOut {
            value: bdk_wallet::bitcoin::Amount::from_sat(50_000),
            script_pubkey: bdk_wallet::bitcoin::ScriptBuf::new(),
        }],
    };
    let transaction_bytes = bdk_wallet::bitcoin::consensus::serialize(&transaction);

    let parsed_transaction = Transaction::new(transaction_bytes.clone()).unwrap();
    assert_eq!(parsed_transaction.serialize(), transaction_bytes);

    let mut transaction_bytes_with_trailing_garbage = transaction_bytes;
    transaction_bytes_with_trailing_garbage.extend_from_slice(&[0xde, 0xad, 0xbe, 0xef]);

    assert!(matches!(
        Transaction::new(transaction_bytes_with_trailing_garbage),
        Err(TransactionError::ParseFailed)
    ));
}

#[test]
fn test_input_conversion_rejects_invalid_taproot_output_key_parity() {
    let control_block = ControlBlock {
        internal_key: vec![
            0x79, 0xbe, 0x66, 0x7e, 0xf9, 0xdc, 0xbb, 0xac, 0x55, 0xa0, 0x62, 0x95, 0xce, 0x87,
            0x0b, 0x07, 0x02, 0x9b, 0xfc, 0xdb, 0x2d, 0xce, 0x28, 0xd9, 0x59, 0xf2, 0x81, 0x5b,
            0x16, 0xf8, 0x17, 0x98,
        ],
        merkle_branch: Vec::new(),
        output_key_parity: 2,
        leaf_version: 0xc0,
    };
    let tap_script = TapScriptEntry {
        script: Arc::new(Script::new(vec![0x51])),
        leaf_version: 0xc0,
    };
    let input = Input {
        non_witness_utxo: None,
        witness_utxo: None,
        partial_sigs: HashMap::new(),
        sighash_type: None,
        redeem_script: None,
        witness_script: None,
        bip32_derivation: HashMap::new(),
        final_script_sig: None,
        final_script_witness: None,
        ripemd160_preimages: HashMap::new(),
        sha256_preimages: HashMap::new(),
        hash160_preimages: HashMap::new(),
        hash256_preimages: HashMap::new(),
        tap_key_sig: None,
        tap_script_sigs: HashMap::new(),
        tap_scripts: HashMap::from([(control_block, tap_script)]),
        tap_key_origins: HashMap::new(),
        tap_internal_key: None,
        tap_merkle_root: None,
        proprietary: HashMap::new(),
        unknown: HashMap::new(),
    };

    let result = BdkInput::try_from(input);

    assert!(matches!(
        result,
        Err(AddForeignUtxoError::InputConversionError { error_message })
            if error_message.contains("invalid output key parity")
    ));
}

#[test]
fn test_input_conversion_rejects_mismatched_taproot_leaf_versions() {
    let control_block = ControlBlock {
        internal_key: vec![
            0x79, 0xbe, 0x66, 0x7e, 0xf9, 0xdc, 0xbb, 0xac, 0x55, 0xa0, 0x62, 0x95, 0xce, 0x87,
            0x0b, 0x07, 0x02, 0x9b, 0xfc, 0xdb, 0x2d, 0xce, 0x28, 0xd9, 0x59, 0xf2, 0x81, 0x5b,
            0x16, 0xf8, 0x17, 0x98,
        ],
        merkle_branch: Vec::new(),
        output_key_parity: 0,
        leaf_version: 0xc0,
    };
    let tap_script = TapScriptEntry {
        script: Arc::new(Script::new(vec![0x51])),
        leaf_version: 0xc2,
    };
    let input = Input {
        non_witness_utxo: None,
        witness_utxo: None,
        partial_sigs: HashMap::new(),
        sighash_type: None,
        redeem_script: None,
        witness_script: None,
        bip32_derivation: HashMap::new(),
        final_script_sig: None,
        final_script_witness: None,
        ripemd160_preimages: HashMap::new(),
        sha256_preimages: HashMap::new(),
        hash160_preimages: HashMap::new(),
        hash256_preimages: HashMap::new(),
        tap_key_sig: None,
        tap_script_sigs: HashMap::new(),
        tap_scripts: HashMap::from([(control_block, tap_script)]),
        tap_key_origins: HashMap::new(),
        tap_internal_key: None,
        tap_merkle_root: None,
        proprietary: HashMap::new(),
        unknown: HashMap::new(),
    };

    let result = BdkInput::try_from(input);

    assert!(matches!(
        result,
        Err(AddForeignUtxoError::InputConversionError { error_message })
            if error_message.contains("does not match control block leaf version")
    ));
}

#[test]
fn test_psbt_spend_utxo() {
    let psbt = sample_psbt();
    let psbt_utxo = psbt.spend_utxo(0);

    assert_eq!(
        psbt_utxo,
        r#"{"value":9536,"script_pubkey":"0020432ae79fce8bf43def0e21fde7d2896cfb9d0c773f6e9ea723d1391012d00f56"}"#,
        "Psbt utxo does not match the expected value"
    );
}

#[test]
fn test_psbt_input_length() {
    let psbt = sample_psbt2();
    let psbt_inputs = psbt.input();

    assert_eq!(psbt_inputs.len(), 1);
}

#[test]
fn test_psbt_input_partial_sigs() {
    let psbt = sample_psbt();
    let psbt_inputs = psbt.input();
    assert_eq!(psbt_inputs.len(), 1);

    let psbt_input = &psbt_inputs[0];

    let partial_sigs = &psbt_input.partial_sigs;
    let signatures_count = partial_sigs.len();
    assert_eq!(signatures_count, 3, "There should be 3 partial signatures");

    let public_key = "032e15f9dfd07dfef5cf33d7c4ae05586e71fb02ff2aef77cbf2c6e69fb4ac8db1";
    let signature: Option<Vec<u8>> = partial_sigs.get(public_key).cloned();
    assert!(
        signature.is_some(),
        "Signature for the given pubkey should be present"
    );

    // Convert signature from bytes to hex string (Including last byte 0x01 for sighash type)
    let signature_hex = DisplayHex::to_lower_hex_string(&signature.unwrap());

    let expected_signature_hex = "3045022100f5bd0e740480b343f6ba14229e337b4063f98d7fdbdf62dc4a10669f2f14d1150220179bc6f0836e97210a3a8b02138c8f2753f340c0ce891a6a51b357b5d54ec6e201";
    assert_eq!(
        signature_hex, expected_signature_hex,
        "Signature hex does not match the expected value"
    );
}

#[test]
fn test_psbt_input_bip32_derivation() {
    let psbt = sample_psbt();
    let psbt_inputs = psbt.input();
    assert_eq!(psbt_inputs.len(), 1);

    let psbt_input = &psbt_inputs[0];
    let bip32_derivations = &psbt_input.bip32_derivation;
    let derivations_count = bip32_derivations.len();
    assert_eq!(derivations_count, 3, "There should be 3 BIP32 derivations");

    let public_key = "032e15f9dfd07dfef5cf33d7c4ae05586e71fb02ff2aef77cbf2c6e69fb4ac8db1";
    let derivation = bip32_derivations.get(public_key);
    assert!(
        derivation.is_some(),
        "BIP32 derivation for the given pubkey should be present"
    );

    let fingerprint = &derivation.unwrap().fingerprint;
    let expected_fingerprint = "09aa4113";
    assert_eq!(
        fingerprint, &expected_fingerprint,
        "Fingerprint does not match the expected value"
    );

    let derivation_path = &derivation.unwrap().path.to_string();
    let expected_derivation_path = "84'/1'/0'/0/0";
    assert_eq!(
        derivation_path, &expected_derivation_path,
        "Derivation path does not match the expected value"
    );
}

#[test]
fn test_psbt_input_witness_script() {
    let psbt = sample_psbt();
    let psbt_inputs = psbt.input();
    assert_eq!(psbt_inputs.len(), 1);

    let psbt_input = &psbt_inputs[0];
    let witness_script = psbt_input
        .witness_script
        .as_ref()
        .expect("Witness script should be present");
    let byte_witness = witness_script.to_bytes();
    let witness_hex = DisplayHex::to_lower_hex_string(&byte_witness);
    let expected_witness_hex = "5221035b4c63ee3a120c481d4d7c6e01e752f00094090cab92dfc24a4e199f7bb0329121032e15f9dfd07dfef5cf33d7c4ae05586e71fb02ff2aef77cbf2c6e69fb4ac8db12103f9a0b32bd9dc97085b6cdeca6c854651018b599b2371aa963f193d805786f85c53ae";
    assert_eq!(
        witness_hex, expected_witness_hex,
        "Witness script hex does not match the expected value"
    );
}

#[test]
fn test_psbt_input_unknown() {
    let psbt = sample_psbt2();
    let psbt_inputs = psbt.input();
    assert_eq!(psbt_inputs.len(), 1);

    let psbt_input = &psbt_inputs[0];
    let unknown = &psbt_input.unknown;

    assert_eq!(unknown.len(), 1, "There should be 1 unknown fields");

    let key = unknown.keys().next().unwrap();
    let value = unknown.get(key).unwrap();
    let expected_key = Key {
        type_value: 9,
        key: vec![0, 1],
    };
    let expected_value_hex = "030405";

    let value_hex = DisplayHex::to_lower_hex_string(value);
    assert_eq!(key, &expected_key, "Unknown key hex does not match");
    assert_eq!(
        value_hex, expected_value_hex,
        "Unknown value hex does not match"
    );
}

#[test]
fn test_psbt_input_proprietary() {
    let psbt = sample_psbt2();
    let psbt_inputs = psbt.input();
    assert_eq!(psbt_inputs.len(), 1);

    let psbt_input = &psbt_inputs[0];
    let proprietary = &psbt_input.proprietary;
    assert_eq!(proprietary.len(), 1, "There should be 1 proprietary fields");
    let key = proprietary.keys().next().unwrap();
    let value = proprietary.get(key).unwrap();
    let expected_key = ProprietaryKey {
        prefix: "prefx".as_bytes().to_vec(),
        subtype: 42,
        key: "test_key".as_bytes().to_vec(),
    };
    let expected_value_hex = "050607";
    let value_hex = DisplayHex::to_lower_hex_string(value);
    assert_eq!(key, &expected_key, "Proprietary key does not match");
    assert_eq!(
        value_hex, expected_value_hex,
        "Proprietary value hex does not match"
    );
}

#[test]
fn test_psbt_output_length() {
    let psbt = sample_psbt();
    let psbt_outputs = psbt.output();

    assert_eq!(psbt_outputs.len(), 2);
}

#[test]
fn test_psbt_output_witness_script() {
    let psbt = sample_psbt();
    let psbt_outputs = psbt.output();
    assert!(!psbt_outputs.is_empty(), "Output should not be empty");
    let output = &psbt_outputs[0];
    let witness_script = output
        .witness_script
        .as_ref()
        .expect("Witness script should be present");
    let byte_witness = witness_script.to_bytes();
    let witness_hex = DisplayHex::to_lower_hex_string(&byte_witness);
    let expected_witness_hex = "522103b72bf1f4c738fb44fadd3333789626fa5f3efb0d695c90d126abea721ef6d417210326ee4ece63eabe2ec81eddb5400ae49af6bd7d26cfa536e4ed1217a15a4a5ed621027a51e6ce68730ec4130e702921c9d6473de8151ebc517d5a83c8df93f48aba8a53ae";
    assert_eq!(
        witness_hex, expected_witness_hex,
        "Witness script hex does not match the expected value"
    );
}

#[test]
fn test_psbt_output_tap_tree() {
    let psbt = sample_psbt_taproot();
    let psbt_outputs = psbt.output();
    assert!(!psbt_outputs.is_empty(), "Output should not be empty");
    let output = &psbt_outputs[1];
    let tap_tree = output
        .tap_tree
        .as_ref()
        .expect("Tap tree should be present");
    let tap_tree_root_hash = tap_tree.root_hash();

    let expected_tap_tree_root_hash =
        "a5cc5e9312d2a08787c6597d71ba00733d0b13357aac952ce4b9519c72ffc2c5";
    assert_eq!(
        tap_tree_root_hash, expected_tap_tree_root_hash,
        "Tap tree root hash does not match the expected value"
    );

    //Check script and version
    let expected_script_hex = "200f7e1b4af070857b37c203c8759915b7cb97ef99f7d3d9c51eb516791cdb7145ac20a2574e343ae4bcee78c2b061e508e5e817bfa7d8ac5a07f20ac9b39e9933df20ba20400d4657d75ff6b396b59c496f61e25d4d2fe489c792a777682f32655387cbcaba529c";
    let expected_leaf_version = Some(192u8); // 0xc0 which is default for Taproot scripts. 192 in decimal

    // Get script and version from the first leaf node
    let node_info = tap_tree.node_info();

    let leaf_nodes = node_info.leaf_nodes();
    let leaf_node = &leaf_nodes[0];
    let script = leaf_node.script();

    let script_byte = script.unwrap().to_bytes();
    let script_hex = DisplayHex::to_lower_hex_string(&script_byte);

    let leaf_version = leaf_node.leaf_version();

    assert_eq!(
        script_hex, expected_script_hex,
        "Tap tree script hex does not match the expected value"
    );
    assert_eq!(
        leaf_version, expected_leaf_version,
        "Tap tree leaf version does not match the expected value"
    );
}

#[test]
fn test_psbt_sign_account_xprv() {
    // A PSBT with a single Taproot key-path input to be signed.
    let psbt = Psbt::new(
        "cHNidP8BAF4CAAAAAU1jsXk14vinaw/FavxEf6I13DTTWcQ3W3qfEO45TulmAAAAAAD/////ASgjAAAAAAAAIlEgXnzxN1lKw2Se0nelATBRTNfinxJWqjQNKLqvwkspeREAAAAAAAEBKxAnAAAAAAAAIlEgXnzxN1lKw2Se0nelATBRTNfinxJWqjQNKLqvwkspeREhFtXKImYR1dqFkU+0ktlTKKLzI4vHT1o4Ukyt7xYanJ5zGQBRWcFzVgAAgAEAAIAAAACAAAAAAAAAAAABFyDVyiJmEdXahZFPtJLZUyii8yOLx09aOFJMre8WGpyecwAA"
            .to_string(),
    )
    .unwrap();

    // The descriptor holding the secret key corresponding to the input above.
    let descriptor = Descriptor::new(
        "tr([5159c173/86h/1h/0h]tprv8gfBCLYgHZLJLhg1DUSY6NN6eNAee3aqt3SE3M1hywpAiFWYGsm6U6B17VDKh8W1SQnatRpZujU5xseJ84nYZmkxPGCngNhmBMVRY2sAZhY/0/*)".to_string(),
        NetworkKind::Test,
    )
    .unwrap();

    // Before signing there is no signature for the input.
    assert!(psbt.input()[0].tap_key_sig.is_none());

    let sign_result = psbt.sign(vec![Arc::new(descriptor)]).unwrap();

    // Exactly one input was signed and there were no signing errors.
    assert!(sign_result.errors.is_empty());
    assert_eq!(sign_result.signed_inputs, vec![0]);

    // After signing the input carries a Taproot key-spend signature.
    assert!(psbt.input()[0].tap_key_sig.is_some());

    let finalized = psbt.finalize();
    assert!(
        finalized.could_finalize,
        "account-xprv signature should be valid and allow finalization: {:?}",
        finalized.errors
    );
}

/// Verifies that a master xprv can sign and finalize a Taproot key-path PSBT.
#[test]
fn test_psbt_sign_master_xprv() {
    let psbt = Psbt::new(
        "cHNidP8BAIkCAAAAAd7Z58uNWmI7QC42edMCsKVfKMy72i68/bT+AzZDlfGWAAAAAAD9////AjUBAQAAAAAAIlEgbor4TTTaKr/DR4vQbGW6FHCQYnjuq0UpNplr8IFEUmgQJwAAAAAAACJRIAibNvaCqBgrW+quV/ypDHIA8Saao97/JxGenDgaZTKPAAAAAAABASvgKAEAAAAAACJRIFGvNAV+rp6xsnJxkEp4563vQ6BioBxl6P93UYjQGA/6IRYj8800YYG7nOzss1f693txGJD9kHZEbDvrlc2kaCSSCxkAkSLZ4FYAAIABAACAAAAAgAAAAAAAAAAAARcgI/PNNGGBu5zs7LNX+vd7cRiQ/ZB2RGw765XNpGgkkgsAAQUgSdyW+m8C7riSF8PKZxCBg2lU3xqZoUe6tTu9rJmBXDghB0nclvpvAu64khfDymcQgYNpVN8amaFHurU7vayZgVw4GQCRItngVgAAgAEAAIAAAACAAQAAAAAAAAAAAQUgmEUFEs04MftraM+doth9Q9GDpsmEp87kv/5tyvunoHIhB5hFBRLNODH7a2jPnaLYfUPRg6bJhKfO5L/+bcr7p6ByGQCRItngVgAAgAEAAIAAAACAAAAAAAEAAAAA"
            .to_string(),
    )
    .unwrap();

    const MASTER: &str = "tprv8ZgxMBicQKsPf2qfrEygW6fdYseJDDrVnDv26PH5BHdvSuG6ecCbHqLVof9yZcMoM31z9ur3tTYbSnr1WBqbGX97CbXcmp5H6qeMpyvx35B";
    let descriptor =
        Descriptor::new(format!("tr({MASTER}/86h/1h/0h/0/*)"), NetworkKind::Test).unwrap();
    let sign_result = psbt.sign(vec![Arc::new(descriptor)]).unwrap();
    assert!(sign_result.errors.is_empty());
    assert_eq!(sign_result.signed_inputs, vec![0]);
    assert!(psbt.input()[0].tap_key_sig.is_some());

    let finalized = psbt.finalize();
    assert!(
        finalized.could_finalize,
        "master-xprv PSBT should finalize: {:?}",
        finalized.errors
    );
}

const SIGN_TEST_PSBT: &str = "cHNidP8BAF4CAAAAAU1jsXk14vinaw/FavxEf6I13DTTWcQ3W3qfEO45TulmAAAAAAD/////ASgjAAAAAAAAIlEgXnzxN1lKw2Se0nelATBRTNfinxJWqjQNKLqvwkspeREAAAAAAAEBKxAnAAAAAAAAIlEgXnzxN1lKw2Se0nelATBRTNfinxJWqjQNKLqvwkspeREhFtXKImYR1dqFkU+0ktlTKKLzI4vHT1o4Ukyt7xYanJ5zGQBRWcFzVgAAgAEAAIAAAACAAAAAAAAAAAABFyDVyiJmEdXahZFPtJLZUyii8yOLx09aOFJMre8WGpyecwAA";
const SIGN_TEST_ACCOUNT_DESCRIPTOR: &str = "tr([5159c173/86h/1h/0h]tprv8gfBCLYgHZLJLhg1DUSY6NN6eNAee3aqt3SE3M1hywpAiFWYGsm6U6B17VDKh8W1SQnatRpZujU5xseJ84nYZmkxPGCngNhmBMVRY2sAZhY/0/*)";
const UNRELATED_TPRV: &str = "tprv8ZgxMBicQKsPf2qfrEygW6fdYseJDDrVnDv26PH5BHdvSuG6ecCbHqLVof9yZcMoM31z9ur3tTYbSnr1WBqbGX97CbXcmp5H6qeMpyvx35B";

/// Descriptors that match no input sign nothing and report no errors.
#[test]
fn test_psbt_sign_non_matching_descriptor_signs_nothing() {
    let psbt = Psbt::new(SIGN_TEST_PSBT.to_string()).unwrap();
    let wrong = Descriptor::new(
        format!("wpkh({UNRELATED_TPRV}/84h/1h/0h/0/*)"),
        NetworkKind::Test,
    )
    .unwrap();

    let sign_result = psbt.sign(vec![Arc::new(wrong)]).unwrap();
    assert!(sign_result.signed_inputs.is_empty());
    assert!(sign_result.errors.is_empty());
    assert!(psbt.input()[0].tap_key_sig.is_none());
}

/// A non-matching descriptor alongside a matching one does not prevent signing.
#[test]
fn test_psbt_sign_multiple_descriptors() {
    let psbt = Psbt::new(SIGN_TEST_PSBT.to_string()).unwrap();
    let wrong = Descriptor::new(
        format!("wpkh({UNRELATED_TPRV}/84h/1h/0h/0/*)"),
        NetworkKind::Test,
    )
    .unwrap();
    let matching =
        Descriptor::new(SIGN_TEST_ACCOUNT_DESCRIPTOR.to_string(), NetworkKind::Test).unwrap();

    let sign_result = psbt
        .sign(vec![Arc::new(wrong), Arc::new(matching)])
        .unwrap();

    assert_eq!(sign_result.signed_inputs, vec![0]);
    assert!(sign_result.errors.is_empty());
    assert!(psbt.input()[0].tap_key_sig.is_some());
}

/// Signing without any secret keys is an error rather than an empty result.
#[test]
fn test_psbt_sign_without_secret_keys_errors() {
    let psbt = Psbt::new(SIGN_TEST_PSBT.to_string()).unwrap();

    assert!(matches!(
        psbt.sign(vec![]),
        Err(PsbtSignError::NoSecretKeys)
    ));

    let public = Descriptor::new(
        "tr(tpubD6NzVbkrYhZ4XgiXtGrdW5XDAPFCL9h7we1vwNCpn8tGbBcgfVYjXyhWo4E1xkh56hjod1RhGjxbaTLV3X4FyWuejifB9jusQ46QzG87VKp/0/*)".to_string(),
        NetworkKind::Test,
    )
    .unwrap();
    assert!(matches!(
        psbt.sign(vec![Arc::new(public)]),
        Err(PsbtSignError::NoSecretKeys)
    ));
}

fn sample_psbt() -> Psbt {
    Psbt::new("cHNidP8BAH0CAAAAAXHl8cCbj84lm1v42e54IGI6CQru/nBXwrPE3q2fiGO4AAAAAAD9////Ar4DAAAAAAAAIgAgYw/rnGd4Bifj8s7TaMgR2tal/lq+L1jVv2Sqd1mxMbJEEQAAAAAAABYAFNVpt8vHYUPZNSF6Hu07uP1YeHts4QsAAAABALUCAAAAAAEBAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD/////BAJ+CwD/////AkAlAAAAAAAAIgAgQyrnn86L9D3vDiH959KJbPudDHc/bp6nI9E5EBLQD1YAAAAAAAAAACZqJKohqe3i9hw/cdHe/T+pmd+jaVN1XGkGiXmZYrSL69g2l06M+QEgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQErQCUAAAAAAAAiACBDKuefzov0Pe8OIf3n0ols+50Mdz9unqcj0TkQEtAPViICAy4V+d/Qff71zzPXxK4FWG5x+wL/Ku93y/LG5p+0rI2xSDBFAiEA9b0OdASAs0P2uhQinjN7QGP5jX/b32LcShBmny8U0RUCIBebxvCDbpchCjqLAhOMjydT80DAzokaalGzV7XVTsbiASICA1tMY+46EgxIHU18bgHnUvAAlAkMq5LfwkpOGZ97sDKRRzBEAiBpmlZwJocNEiKLxexEX0Par6UgG8a89AklTG3/z9AHlAIgQH/ybCvfKJzr2dq0+IyueDebm7FamKIJdzBYWMXRr/wBIgID+aCzK9nclwhbbN7KbIVGUQGLWZsjcaqWPxk9gFeG+FxIMEUCIQDRPBzb0i9vaUmxCcs1yz8uq4tq1mdDAYvvYn3isKEhFAIgfmeTLLzMo0mmQ23ooMnyx6iPceE8xV5CvARuJsd88tEBAQVpUiEDW0xj7joSDEgdTXxuAedS8ACUCQyrkt/CSk4Zn3uwMpEhAy4V+d/Qff71zzPXxK4FWG5x+wL/Ku93y/LG5p+0rI2xIQP5oLMr2dyXCFts3spshUZRAYtZmyNxqpY/GT2AV4b4XFOuIgYDLhX539B9/vXPM9fErgVYbnH7Av8q73fL8sbmn7SsjbEYCapBE1QAAIABAACAAAAAgAAAAAAAAAAAIgYDW0xj7joSDEgdTXxuAedS8ACUCQyrkt/CSk4Zn3uwMpEY2bvrelQAAIABAACAAAAAgAAAAAAAAAAAIgYD+aCzK9nclwhbbN7KbIVGUQGLWZsjcaqWPxk9gFeG+FwYAKVFVFQAAIABAACAAAAAgAAAAAAAAAAAAAEBaVIhA7cr8fTHOPtE+t0zM3iWJvpfPvsNaVyQ0Sar6nIe9tQXIQMm7k7OY+q+Lsge3bVACuSa9r19Js+lNuTtEhehWkpe1iECelHmzmhzDsQTDnApIcnWRz3oFR68UX1ag8jfk/SKuopTriICAnpR5s5ocw7EEw5wKSHJ1kc96BUevFF9WoPI35P0irqKGAClRVRUAACAAQAAgAAAAIABAAAAAAAAACICAybuTs5j6r4uyB7dtUAK5Jr2vX0mz6U25O0SF6FaSl7WGAmqQRNUAACAAQAAgAAAAIABAAAAAAAAACICA7cr8fTHOPtE+t0zM3iWJvpfPvsNaVyQ0Sar6nIe9tQXGNm763pUAACAAQAAgAAAAIABAAAAAAAAAAAA".to_string())
        .unwrap()
}

fn sample_psbt2() -> Psbt {
    Psbt::new("cHNidP8BAFMBAAAAATkUkZZWjQ4TAMqaOkez2dl2+5yBsfd38qS6x8fkjesmAQAAAAD/////AXL++E4sAAAAF6kUM5cluiHv1irHU6m80GfWx6ajnQWHAAAAAE8BBIiyHgAAAAAAAAAAAIc9/4HAL1JWI/0f5RZ+rDpVoEnePTFLtC7iJ//tN9UIAzmjYBMwFZfa70H75ZOgLMUT0LVVJ+wt8QUOLo/0nIXCDN6tvu8AAACAAQAAABD8BXByZWZ4KnRlc3Rfa2V5AwUGBwMJAAEDAwQFAAEAjwEAAAAAAQGJo8ceq00g4Dcbu6TMaY+ilclGOvouOX+FM8y2L5Vn5QEAAAAXFgAUvhjRUqmwEgOdrz2n3k9TNJ7suYX/////AXL++E4sAAAAF6kUM5cluiHv1irHU6m80GfWx6ajnQWHASED0uFWdJQbrUqZY3LLh+GFbTZSYG2YVi/jnF6efkE/IQUAAAAAAQEgcv74TiwAAAAXqRQzlyW6Ie/WKsdTqbzQZ9bHpqOdBYciAgM5iA3JI5S3NV49BDn6KDwx3nWQgS6gEcQkXAZ0poXog0cwRAIgT2fir7dhQtRPrliiSV0zo0GdqibNDbjQTzRStjKJrA8CIBB2Kp+2fpTMXK2QJvbcmf9/Bw9CeNMPvH0Mhp3TjH/nAQEDBIMAAAABBAFRIgYDOYgNySOUtzVePQQ5+ig8Md51kIEuoBHEJFwGdKaF6IMM3q2+7wAAAIABAAAAAQgGAgIBAwEFFQoYn3yLGjhv/o7tkbODDHp7zR53jAIBAiELoShx/uIQ+4YZKR6uoZRYHL0lMeSyN1nSJfaAaSP2MiICAQIVDBXMSeGRy8Ug2RlEYApct3r2qjKRAgECIQ12pWrO2RXSUT3NhMLDeLLoqlzWMrW3HKLyrFsOOmSb2wIBAhD8BXByZWZ4KnRlc3Rfa2V5AwUGBwMJAAEDAwQFACICAzmIDckjlLc1Xj0EOfooPDHedZCBLqARxCRcBnSmheiDDN6tvu8AAACAAQAAABD8BXByZWZ4KnRlc3Rfa2V5AwUGBwMJAAEDAwQFAA==".to_string())
        .unwrap()
}

fn sample_psbt_taproot() -> Psbt {
    Psbt::new("cHNidP8BAH0CAAAAARblbcPN67JMY1pAsqbkYuqfh+OffiMD1PXBKuohxHUhAAAAAAD9////AkQRAAAAAAAAFgAU1Wm3y8dhQ9k1IXoe7Tu4/Vh4e2wVv/UFAAAAACJRILJL6QjSVc9B74yO2wV9qJ1D2HkxpgKV/LRX3dOOV+uMOAMAAAABASsA4fUFAAAAACJRIMSkYUKwqnaNBsaJxcZ1MKFYDd+ZEmqOaLTAGheYLSWeQRQZmDg8WRPva5p6l4cMrRyqdLSCYC74Gk1Mn1aimc9eDHAZu3+0gymYN/cLd5pvviwpc9YiW6HwxS7yCJ5umnS6QFa6MEJrll8dUVdGve8T2Q7nNfN27yTe0dWHAMEL4AvvpJddyZugvr1WuK5CfNdNvHUfuHsWalE8dXsM2XYvy4UiFcEZmDg8WRPva5p6l4cMrRyqdLSCYC74Gk1Mn1aimc9eDGkgGZg4PFkT72uaepeHDK0cqnS0gmAu+BpNTJ9WopnPXgysIGzdf1E91bpWIz3gwC+dFe5OS1a+SUQsP12wvvnaryY4uiCU7qCfqcnKJ7j6aL4hZr1iSn3Rrt04wcmnQwovyqPzWbpSnMAhFhmYODxZE+9rmnqXhwytHKp0tIJgLvgaTUyfVqKZz14MOQFwGbt/tIMpmDf3C3eab74sKXPWIluh8MUu8giebpp0ur6IapxWAACAAQAAgAAAAIAAAAAAAAAAACEWbN1/UT3VulYjPeDAL50V7k5LVr5JRCw/XbC++dqvJjg5AXAZu3+0gymYN/cLd5pvviwpc9YiW6HwxS7yCJ5umnS6WyNan1YAAIABAACAAAAAgAAAAAAAAAAAIRaU7qCfqcnKJ7j6aL4hZr1iSn3Rrt04wcmnQwovyqPzWTkBcBm7f7SDKZg39wt3mm++LClz1iJbofDFLvIInm6adLqsWpreVgAAgAEAAIAAAACAAAAAAAAAAAABFyAZmDg8WRPva5p6l4cMrRyqdLSCYC74Gk1Mn1aimc9eDAEYIHAZu3+0gymYN/cLd5pvviwpc9YiW6HwxS7yCJ5umnS6AAABBSAPfhtK8HCFezfCA8h1mRW3y5fvmffT2cUetRZ5HNtxRQEGawDAaCAPfhtK8HCFezfCA8h1mRW3y5fvmffT2cUetRZ5HNtxRawgoldONDrkvO54wrBh5Qjl6Be/p9isWgfyCsmznpkz3yC6IEANRlfXX/azlrWcSW9h4l1NL+SJx5Knd2gvMmVTh8vKulKcIQcPfhtK8HCFezfCA8h1mRW3y5fvmffT2cUetRZ5HNtxRTkBpcxekxLSoIeHxll9cboAcz0LEzV6rJUs5LlRnHL/wsW+iGqcVgAAgAEAAIAAAACAAQAAAAAAAAAhB0ANRlfXX/azlrWcSW9h4l1NL+SJx5Knd2gvMmVTh8vKOQGlzF6TEtKgh4fGWX1xugBzPQsTNXqslSzkuVGccv/Cxaxamt5WAACAAQAAgAAAAIABAAAAAAAAACEHoldONDrkvO54wrBh5Qjl6Be/p9isWgfyCsmznpkz3yA5AaXMXpMS0qCHh8ZZfXG6AHM9CxM1eqyVLOS5UZxy/8LFWyNan1YAAIABAACAAAAAgAEAAAAAAAAAAA==".to_string())
        .unwrap()
}

/// A PSBT whose only input has a `non_witness_utxo` with fewer outputs than the input's
/// `previous_output.vout` and no `witness_utxo` (#1180).
fn psbt_with_out_of_range_non_witness_utxo() -> Psbt {
    use bdk_wallet::bitcoin::{
        absolute, hashes::Hash, psbt::Psbt as BdkPsbt, transaction, Amount, OutPoint, ScriptBuf,
        Transaction as BdkTransaction, TxIn, TxOut, Txid,
    };

    let tx = BdkTransaction {
        version: transaction::Version::TWO,
        lock_time: absolute::LockTime::ZERO,
        input: vec![TxIn {
            previous_output: OutPoint::new(Txid::hash(b"x"), 5),
            ..Default::default()
        }],
        output: vec![TxOut {
            value: Amount::from_sat(1000),
            script_pubkey: ScriptBuf::new(),
        }],
    };
    let mut psbt = BdkPsbt::from_unsigned_tx(tx).unwrap();
    psbt.inputs[0].non_witness_utxo = Some(BdkTransaction {
        version: transaction::Version::TWO,
        lock_time: absolute::LockTime::ZERO,
        input: vec![],
        output: vec![],
    });
    Psbt::new(psbt.to_string()).unwrap()
}

#[test]
fn test_psbt_with_out_of_range_non_witness_utxo_returns_errors() {
    use crate::error::{ExtractTxError, PsbtFinalizeError};
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let psbt = psbt_with_out_of_range_non_witness_utxo();
    let result = catch_unwind(AssertUnwindSafe(|| psbt.extract_tx()));
    assert!(matches!(result, Ok(Err(ExtractTxError::MissingInputValue))));

    let psbt = psbt_with_out_of_range_non_witness_utxo();
    let max_fee_rate = Arc::new(FeeRate::from_sat_per_vb(1000).unwrap());
    let result = catch_unwind(AssertUnwindSafe(|| {
        psbt.extract_tx_with_fee_rate_limit(max_fee_rate.clone())
    }));
    assert!(matches!(result, Ok(Err(ExtractTxError::MissingInputValue))));

    let psbt = psbt_with_out_of_range_non_witness_utxo();
    let finalized =
        catch_unwind(AssertUnwindSafe(|| psbt.finalize())).expect("finalize must not panic");
    assert!(!finalized.could_finalize);
    let errors = finalized
        .errors
        .expect("finalize must report the invalid input");
    assert!(matches!(
        errors.as_slice(),
        [PsbtFinalizeError::InputError { index: 0, .. }]
    ));

    // The PSBT stays usable: its mutex is not poisoned.
    assert!(psbt.fee().is_err());
}
