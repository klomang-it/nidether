// Wallet code is exempt from the arithmetic-side-effects lint.
#![allow(clippy::arithmetic_side_effects)]

use nidether_cli_lib::nidether_cli;
use wasm_bindgen::prelude::*;
use workflow_terminal::Options;
use workflow_terminal::Result;

#[wasm_bindgen]
pub async fn load_nidether_wallet_cli() -> Result<()> {
    let options = Options { ..Options::default() };
    nidether_cli(options, None).await?;
    Ok(())
}
