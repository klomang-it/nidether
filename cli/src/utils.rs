use crate::error::Error;
use crate::result::Result;
use nidether_consensus_core::constants::SENTHER_PER_NIDETHER;
use std::fmt::Display;

pub fn try_parse_required_nonzero_nidether_as_senther_u64<S: ToString + Display>(nidether_amount: Option<S>) -> Result<u64> {
    if let Some(nidether_amount) = nidether_amount {
        let senther_amount = nidether_amount
            .to_string()
            .parse::<f64>()
            .map_err(|_| Error::custom(format!("Supplied Nidether amount is not valid: '{nidether_amount}'")))?
            * SENTHER_PER_NIDETHER as f64;
        if senther_amount < 0.0 {
            Err(Error::custom("Supplied Nidether amount is not valid: '{nidether_amount}'"))
        } else {
            let senther_amount = senther_amount as u64;
            if senther_amount == 0 {
                Err(Error::custom("Supplied required nidether amount must not be a zero: '{nidether_amount}'"))
            } else {
                Ok(senther_amount)
            }
        }
    } else {
        Err(Error::custom("Missing Nidether amount"))
    }
}

pub fn try_parse_required_nidether_as_senther_u64<S: ToString + Display>(nidether_amount: Option<S>) -> Result<u64> {
    if let Some(nidether_amount) = nidether_amount {
        let senther_amount = nidether_amount
            .to_string()
            .parse::<f64>()
            .map_err(|_| Error::custom(format!("Supplied Kasapa amount is not valid: '{nidether_amount}'")))?
            * SENTHER_PER_NIDETHER as f64;
        if senther_amount < 0.0 {
            Err(Error::custom("Supplied Nidether amount is not valid: '{nidether_amount}'"))
        } else {
            Ok(senther_amount as u64)
        }
    } else {
        Err(Error::custom("Missing Nidether amount"))
    }
}

pub fn try_parse_optional_nidether_as_senther_i64<S: ToString + Display>(nidether_amount: Option<S>) -> Result<Option<i64>> {
    if let Some(nidether_amount) = nidether_amount {
        let senther_amount = nidether_amount
            .to_string()
            .parse::<f64>()
            .map_err(|_e| Error::custom(format!("Supplied Kasapa amount is not valid: '{nidether_amount}'")))?
            * SENTHER_PER_NIDETHER as f64;
        if senther_amount < 0.0 {
            Err(Error::custom("Supplied Nidether amount is not valid: '{nidether_amount}'"))
        } else {
            Ok(Some(senther_amount as i64))
        }
    } else {
        Ok(None)
    }
}
