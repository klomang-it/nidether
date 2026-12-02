//!
//! Nidether value formatting and parsing utilities.
//!

use crate::result::Result;
use nidether_addresses::Address;
use nidether_consensus_core::constants::*;
use nidether_consensus_core::network::NetworkType;
use separator::{Separatable, separated_float, separated_int, separated_uint_with_output};
use workflow_log::style;

pub fn try_nidether_str_to_senther<S: Into<String>>(s: S) -> Result<Option<u64>> {
    let s: String = s.into();
    let amount = s.trim();
    if amount.is_empty() {
        return Ok(None);
    }

    Ok(Some(str_to_senther(amount)?))
}

pub fn try_nidether_str_to_senther_i64<S: Into<String>>(s: S) -> Result<Option<i64>> {
    let s: String = s.into();
    let amount = s.trim();
    if amount.is_empty() {
        return Ok(None);
    }

    let amount = amount.parse::<f64>()? * SENTHER_PER_NIDETHER as f64;
    Ok(Some(amount as i64))
}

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

#[inline]
pub fn senther_to_nidether_string_with_trailing_zeroes_and_suffix(senther: u64, network_type: &NetworkType) -> String {
    let nid = senther_to_nidether_string_with_trailing_zeroes(senther);
    let suffix = nidether_suffix(network_type);
    format!("{nid} {suffix}")
}

pub fn format_address_colors(address: &Address, range: Option<usize>) -> String {
    let address = address.to_string();

    let parts = address.split(':').collect::<Vec<&str>>();
    let prefix = style(parts[0]).dim();
    let payload = parts[1];
    let range = range.unwrap_or(6);
    let start = range;
    let finish = payload.len() - range;

    let left = &payload[0..start];
    let center = style(&payload[start..finish]).dim();
    let right = &payload[finish..];

    format!("{prefix}:{left}:{center}:{right}")
}

fn str_to_senther(amount: &str) -> Result<u64> {
    let Some(dot_idx) = amount.find('.') else {
        return Ok(amount.parse::<u64>()? * SENTHER_PER_NIDETHER);
    };
    let integer = amount[..dot_idx].parse::<u64>()? * SENTHER_PER_NIDETHER;
    let decimal = &amount[dot_idx + 1..];
    let decimal_len = decimal.len();
    let decimal = if decimal_len == 0 {
        0
    } else if decimal_len <= 8 {
        decimal.parse::<u64>()? * 10u64.pow(8 - decimal_len as u32)
    } else {
        // TODO - discuss how to handle values longer than 8 decimal places
        // (reject, truncate, ceil(), etc.)
        decimal[..8].parse::<u64>()?
    };
    Ok(integer + decimal)
}
