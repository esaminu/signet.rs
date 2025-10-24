use alloc::vec::Vec;
use borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};

use crate::bitcoin::BitcoinTransaction;

/// A Partially Signed Bitcoin Transaction (PSBT) as defined by BIP-174.
///
/// PSBT is a format for representing Bitcoin transactions that may not be fully signed yet.
/// It contains the unsigned transaction along with metadata needed for signing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct Psbt {
    /// The unsigned transaction.
    pub unsigned_tx: BitcoinTransaction,
    /// Extended public keys used in this PSBT.
    pub xpub: Vec<(Vec<u8>, Vec<u8>)>,
    /// Proprietary global fields.
    pub proprietary: Vec<(Vec<u8>, Vec<u8>)>,
    /// Unknown global fields.
    pub unknown: Vec<(Vec<u8>, Vec<u8>)>,
    /// Per-input data.
    pub inputs: Vec<Input>,
    /// Per-output data.
    pub outputs: Vec<Output>,
}

/// Per-input PSBT data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize, Default)]
pub struct Input {
    /// The non-witness UTXO (full previous transaction).
    pub non_witness_utxo: Option<BitcoinTransaction>,
    /// The witness UTXO (just the output being spent).
    pub witness_utxo: Option<Vec<u8>>,
    /// Partial signatures.
    pub partial_sigs: Vec<(Vec<u8>, Vec<u8>)>,
    /// SIGHASH type to be used for this input.
    pub sighash_type: Option<u32>,
    /// Redeem script for P2SH.
    pub redeem_script: Option<Vec<u8>>,
    /// Witness script for P2WSH.
    pub witness_script: Option<Vec<u8>>,
    /// BIP32 derivation paths.
    pub bip32_derivation: Vec<(Vec<u8>, Vec<u8>)>,
    /// Final scriptSig.
    pub final_script_sig: Option<Vec<u8>>,
    /// Final scriptWitness.
    pub final_script_witness: Option<Vec<Vec<u8>>>,
    /// Proprietary input fields.
    pub proprietary: Vec<(Vec<u8>, Vec<u8>)>,
    /// Unknown input fields.
    pub unknown: Vec<(Vec<u8>, Vec<u8>)>,
}

/// Per-output PSBT data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize, Default)]
pub struct Output {
    /// Redeem script for P2SH outputs.
    pub redeem_script: Option<Vec<u8>>,
    /// Witness script for P2WSH outputs.
    pub witness_script: Option<Vec<u8>>,
    /// BIP32 derivation paths.
    pub bip32_derivation: Vec<(Vec<u8>, Vec<u8>)>,
    /// Proprietary output fields.
    pub proprietary: Vec<(Vec<u8>, Vec<u8>)>,
    /// Unknown output fields.
    pub unknown: Vec<(Vec<u8>, Vec<u8>)>,
}

impl Psbt {
    pub fn from_unsigned_tx(tx: BitcoinTransaction) -> Self {
        Self {
            unsigned_tx: tx.clone(),
            xpub: Vec::new(),
            proprietary: Vec::new(),
            unknown: Vec::new(),
            inputs: alloc::vec![Input::default(); tx.input.len()],
            outputs: alloc::vec![Output::default(); tx.output.len()],
        }
    }

    pub fn update_input_with_witness_utxo(
        &mut self,
        input_index: usize,
        script_pubkey: Vec<u8>,
        value: u64,
    ) -> Result<(), &'static str> {
        if input_index >= self.inputs.len() {
            return Err("Input index out of bounds");
        }

        let mut utxo_bytes = Vec::new();
        utxo_bytes.extend_from_slice(&value.to_le_bytes());

        use crate::bitcoin::encoding::{utils::VarInt, Encodable};
        VarInt(script_pubkey.len() as u64)
            .encode(&mut utxo_bytes)
            .map_err(|_| "Failed to encode script length")?;
        utxo_bytes.extend_from_slice(&script_pubkey);

        self.inputs[input_index].witness_utxo = Some(utxo_bytes);
        Ok(())
    }

    pub fn update_input_with_non_witness_utxo(
        &mut self,
        input_index: usize,
        prev_tx: BitcoinTransaction,
    ) -> Result<(), &'static str> {
        if input_index >= self.inputs.len() {
            return Err("Input index out of bounds");
        }

        self.inputs[input_index].non_witness_utxo = Some(prev_tx);
        Ok(())
    }

    pub fn update_input_with_sighash_type(
        &mut self,
        input_index: usize,
        sighash_type: u32,
    ) -> Result<(), &'static str> {
        if input_index >= self.inputs.len() {
            return Err("Input index out of bounds");
        }

        self.inputs[input_index].sighash_type = Some(sighash_type);
        Ok(())
    }

    pub fn update_input_with_bip32_derivation(
        &mut self,
        input_index: usize,
        pubkey: Vec<u8>,
        derivation: Vec<u8>,
    ) -> Result<(), &'static str> {
        if input_index >= self.inputs.len() {
            return Err("Input index out of bounds");
        }

        self.inputs[input_index]
            .bip32_derivation
            .push((pubkey, derivation));
        Ok(())
    }

    pub fn update_output_with_bip32_derivation(
        &mut self,
        output_index: usize,
        pubkey: Vec<u8>,
        derivation: Vec<u8>,
    ) -> Result<(), &'static str> {
        if output_index >= self.outputs.len() {
            return Err("Output index out of bounds");
        }

        self.outputs[output_index]
            .bip32_derivation
            .push((pubkey, derivation));
        Ok(())
    }

    pub fn get_txid(&self) -> [u8; 32] {
        self.unsigned_tx.txid()
    }

    pub fn get_txid_hex(&self) -> alloc::string::String {
        self.unsigned_tx.txid_hex()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bitcoin::types::*;
    use crate::{TransactionBuilder, TxBuilder, BITCOIN};
    use alloc::vec;

    #[test]
    fn test_psbt_from_unsigned_tx() {
        let tx = TransactionBuilder::new::<BITCOIN>()
            .version(Version::Two)
            .inputs(vec![TxIn {
                previous_output: OutPoint::new(Txid(Hash::all_zeros()), 0),
                script_sig: ScriptBuf::default(),
                sequence: Sequence::MAX,
                witness: Witness::default(),
            }])
            .outputs(vec![TxOut {
                value: Amount::from_sat(500_000_000),
                script_pubkey: ScriptBuf::default(),
            }])
            .lock_time(LockTime::from_height(0).unwrap())
            .build();

        let psbt = Psbt::from_unsigned_tx(tx.clone());

        assert_eq!(psbt.unsigned_tx, tx);
        assert_eq!(psbt.inputs.len(), 1);
        assert_eq!(psbt.outputs.len(), 1);
        assert!(psbt.xpub.is_empty());
        assert!(psbt.proprietary.is_empty());
        assert!(psbt.unknown.is_empty());
    }

    #[test]
    fn test_psbt_to_psbt_method() {
        let tx = TransactionBuilder::new::<BITCOIN>()
            .version(Version::One)
            .inputs(vec![TxIn {
                previous_output: OutPoint::new(Txid(Hash::all_zeros()), 0),
                script_sig: ScriptBuf::default(),
                sequence: Sequence::MAX,
                witness: Witness::default(),
            }])
            .outputs(vec![
                TxOut {
                    value: Amount::from_sat(100_000_000),
                    script_pubkey: ScriptBuf::default(),
                },
                TxOut {
                    value: Amount::from_sat(200_000_000),
                    script_pubkey: ScriptBuf::default(),
                },
            ])
            .lock_time(LockTime::from_height(0).unwrap())
            .build();

        let psbt = tx.to_psbt();

        assert_eq!(psbt.inputs.len(), 1);
        assert_eq!(psbt.outputs.len(), 2);
    }
}
