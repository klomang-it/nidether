use nidether_consensus_core::constants::*;
use nidether_consensus_core::network::NetworkType;
use separator::{Separatable, separated_float, separated_int, separated_uint_with_output};

#[inline]
pub fn senther_to_nidether(senther: u64) -> f64 {
    senther as f64 / SENTHER_PER_NIDETHER as f64
}

#[inline]
pub fn nidether_to_senther(nidether: f64) -> u64 {
    (nidether * SENTHER_PER_NIDETHER as f64) as u64
}

#[inline]
pub fn senther_to_nidether_string(senther: u64) -> String {
    senther_to_nidether(senther).separated_string()
}

#[inline]
pub fn senther_to_nidether_string_with_trailing_zeroes(senther: u64) -> String {
    separated_float!(format!("{:.8}", senther_to_nidether(senther)))
}

pub fn nidether_suffix(network_type: &NetworkType) -> &'static str {
    match network_type {
        NetworkType::Mainnet => "NID",
        NetworkType::Testnet => "TNID",
        NetworkType::Simnet => "SNID",
        NetworkType::Devnet => "DNID",
    }
}

#[inline]
pub fn senther_to_nidether_string_with_suffix(senther: u64, network_type: &NetworkType) -> String {
    let nid = senther_to_nidether_string(senther);
    let suffix = nidether_suffix(network_type);
    format!("{nid} {suffix}")
}
