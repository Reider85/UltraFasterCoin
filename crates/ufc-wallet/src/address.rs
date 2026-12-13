//! bech32-адреса: HRP по `chain_id` (ARCHITECT §3.10, ADR-0006).

use crate::error::Error;
use bech32::{Bech32, Hrp};

/// Сеть, определяющая HRP адреса.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressNetwork {
    /// `ufc1...` (chain_id = 1).
    Mainnet,
    /// `tufc1...` (chain_id = 2).
    Testnet,
    /// `rufc1...` (chain_id = 3).
    Regtest,
}

impl AddressNetwork {
    /// Преобразует `chain_id` в сеть.
    pub fn from_chain_id(chain_id: u16) -> Result<Self, Error> {
        match chain_id {
            1 => Ok(Self::Mainnet),
            2 => Ok(Self::Testnet),
            3 => Ok(Self::Regtest),
            other => Err(Error::InvalidChainId { chain_id: other }),
        }
    }

    /// Возвращает human-readable part (без разделителя `1`).
    pub fn hrp(self) -> &'static str {
        match self {
            Self::Mainnet => "ufc",
            Self::Testnet => "tufc",
            Self::Regtest => "rufc",
        }
    }
}

/// Кодирует адрес из байт открытого ключа.
pub fn encode_address(network: AddressNetwork, pubkey: &[u8]) -> Result<String, Error> {
    let hrp = Hrp::parse(network.hrp()).map_err(|_| Error::InvalidNetworkHrp)?;
    Ok(bech32::encode::<Bech32>(hrp, pubkey)?)
}

/// Декодирует адрес; неверный checksum → типизированная ошибка.
pub fn decode_address(address: &str) -> Result<(AddressNetwork, Vec<u8>), Error> {
    let (hrp, payload) = bech32::decode(address)?;
    let network = match hrp.as_str() {
        "ufc" => AddressNetwork::Mainnet,
        "tufc" => AddressNetwork::Testnet,
        "rufc" => AddressNetwork::Regtest,
        _ => return Err(Error::InvalidNetworkHrp),
    };
    Ok((network, payload))
}
