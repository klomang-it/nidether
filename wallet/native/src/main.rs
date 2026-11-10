// Wallet code is exempt from the arithmetic-side-effects lint.
#![allow(clippy::arithmetic_side_effects)]

use nidether_cli_lib::{TerminalOptions, nidether_cli};

#[tokio::main]
async fn main() {
    let result = nidether_cli(TerminalOptions::new().with_prompt("$ "), None).await;
    if let Err(err) = result {
        println!("{err}");
    }
}
