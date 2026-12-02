/*!
# Rusty Nidether WASM32 bindings

[<img alt="github" src="https://img.shields.io/badge/github-nidethernet/rusty--nidether-8da0cb?style=for-the-badge&labelColor=555555&color=8da0cb&logo=github" height="20">](https://github.com/nidethernet/rusty-nidether/tree/master/wasm)
[<img alt="crates.io" src="https://img.shields.io/crates/v/nidether-wasm.svg?maxAge=2592000&style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/nidether-wasm)
[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-nidether--wasm-56c2a5?maxAge=2592000&style=for-the-badge&logo=docs.rs" height="20">](https://docs.rs/nidether-wasm)
<img alt="license" src="https://img.shields.io/crates/l/nidether-wasm.svg?maxAge=2592000&color=6ac&style=for-the-badge&logoColor=fff" height="20">

<br>

Rusty-Nidether WASM32 bindings offer direct integration of Rust code and Rusty-Nidether
codebase within JavaScript environments such as Node.js and Web Browsers.

## Documentation

- [**Integrating with Nidether** guide](https://nidether.aspectron.org/)
- [Rust SDK documentation (**Rustdoc**)](https://docs.rs/nidether-wasm/)
- [TypeScript documentation (**JSDoc**)](https://nidether.aspectron.org/docs/)

Please note that while WASM directly binds JavaScript and Rust resources, their names on JavaScript side
are different from their name in Rust as they conform to the 'camelCase' convention in JavaScript and
to the 'snake_case' convention in Rust.

## Interfaces

The APIs are currently separated into the following groups (this will be expanded in the future):

- **Consensus Client API** — Bindings for primitives related to transactions.
- **RPC API** — [RPC interface bindings](nidether_wrpc_wasm::client) for the Nidether node using WebSocket (wRPC) connections.
- **Wallet SDK** — API for async core wallet processing tasks.
- **Wallet API** — A rust implementation of the fully-featured wallet usable in the native Rust, Browser or NodeJs and Bun environments.

## NPM Modules

For JavaScript / TypeScript environments, there are two
available NPM modules:

- <https://www.npmjs.com/package/nidether>
- <https://www.npmjs.com/package/nidether-wasm>

The `nidether-wasm` module is a pure WASM32 module that includes
the entire wallet framework, but does not support RPC due to an absence
of a native WebSocket in NodeJs environment, while
the `nidether` module includes `websocket` package dependency simulating
the W3C WebSocket and due to this supports RPC.

NOTE: for security reasons it is always recommended to build WASM SDK from source or
download pre-built redistributables from releases or development builds.

## Building as a Rust dependency (`wasm32-unknown-unknown`)

If you depend on `nidether-wasm` (or the other Nidether wasm crates) **from Rust** and
build for the `wasm32-unknown-unknown` target, you must select a `getrandom`
backend in **your own** build configuration. Some transitive dependencies use
`getrandom` 0.3, whose web backend cannot be chosen by a library — it has to be
selected by the final build. Add the following to your crate's
`.cargo/config.toml`:

```toml
[target.wasm32-unknown-unknown]
rustflags = ["--cfg", 'getrandom_backend="wasm_js"']
```

(equivalently, export `RUSTFLAGS='--cfg getrandom_backend="wasm_js"'`). Without
this, the build fails with *"the wasm32-unknown-unknown targets are not supported
by default … you may need to enable the `wasm_js` configuration flag"*. This
crate applies the setting for its own builds, but a `.cargo/config.toml` does not
propagate to downstream crates, so each consuming project must set it. This only
applies to `wasm32-unknown-unknown`; native and `wasm32-wasi` targets are
unaffected.

## Examples

JavaScript examples for using this framework can be found at:
<https://github.com/nidethernet/rusty-nidether/tree/master/wasm/nodejs>

## WASM32 Binaries

For pre-built browser-compatible WASM32 redistributables of this
framework please see the releases section of the Rusty Nidether
repository at <https://github.com/nidethernet/rusty-nidether/releases>.

## Development Builds

The latest development builds from <https://nidether.aspectron.org/nightly/downloads/>.
Development builds typically contain fixes and improvements that are not yet available in
stable releases. Additional information can be found at
<https://aspectron.org/en/projects/nidether-wasm.html>.

## Using RPC

No special handling is required to use the RPC client
in **Browser** or **Bun** environments due to the fact that
these environments provide native WebSocket support.

**NODEJS:** If you are building from source, to use WASM RPC client
in the NodeJS environment, you need to introduce a global W3C WebSocket
object before loading the WASM32 library (to simulate the browser behavior).
You can the [WebSocket](https://www.npmjs.com/package/websocket)
module that offers W3C WebSocket compatibility and is compatible
with Nidether RPC implementation.

You can use the following shims:

```js
// WebSocket
globalThis.WebSocket = require('websocket').w3cwebsocket;
```

## Loading in a Web App

```html
<html>
    <head>
        <script type="module">
            import * as nidether_wasm from './nidether/nidether-wasm.js';
            (async () => {
                const nidether = await nidether_wasm.default('./nidether/nidether-wasm_bg.wasm');
                // ...
            })();
        </script>
    </head>
    <body></body>
</html>
```

## Loading in a Node.js App

```javascript
// W3C WebSocket module shim
// this is provided by NPM `nidether` module and is only needed
// if you are building WASM libraries for NodeJS from source
// globalThis.WebSocket = require('websocket').w3cwebsocket;

let {RpcClient,Encoding,initConsolePanicHook} = require('./nidether-rpc');

// enabling console panic hooks allows WASM to print panic details to console
// initConsolePanicHook();
// enabling browser panic hooks will create a full-page DIV with panic details
// this is useful for mobile devices where console is not available
// initBrowserPanicHook();

// if port is not specified, it will use the default port for the specified network
const rpc = new RpcClient("127.0.0.1", Encoding.Borsh, "testnet-10");
const rpc = new RpcClient({
    url : "127.0.0.1",
    encoding : Encoding.Borsh,
    networkId : "testnet-10"
});


(async () => {
    try {
        await rpc.connect();
        let info = await rpc.getInfo();
        console.log(info);
    } finally {
        await rpc.disconnect();
    }
})();
```

For more details, please follow the [**Integrating with Nidether**](https://nidether.aspectron.org/) guide.

*/

#![allow(unused_imports)]

#[cfg(all(
    any(feature = "wasm32-sdk", feature = "wasm32-rpc", feature = "wasm32-core", feature = "wasm32-keygen"),
    not(target_arch = "wasm32")
))]
compile_error!(
    "`nidether-wasm` crate for WASM32 target must be built with `--features wasm32-sdk|wasm32-rpc|wasm32-core|wasm32-keygen`"
);

mod version;
pub use version::*;

cfg_if::cfg_if! {

    if #[cfg(feature = "wasm32-sdk")] {

        pub use nidether_addresses::{Address, Version as AddressVersion};
        pub use nidether_consensus_core::tx::{ScriptPublicKey, Transaction, TransactionInput, TransactionOutpoint, TransactionOutput};
        pub use nidether_pow::wasm::*;
        pub use nidether_txscript::wasm::*;
        pub use nidether_txscript_zk_sdk::wasm::*;

        pub mod rpc {
            //! Nidether RPC interface
            //!

            pub mod messages {
                //! Nidether RPC messages
                pub use nidether_rpc_core::model::message::*;
            }
            pub use nidether_rpc_core::api::rpc::RpcApi;
            pub use nidether_rpc_core::wasm::message::*;

            pub use nidether_wrpc_wasm::client::*;
            pub use nidether_wrpc_wasm::resolver::*;
            pub use nidether_wrpc_wasm::notify::*;
        }

        pub use nidether_consensus_wasm::*;
        pub use nidether_wallet_core::wasm::*;
        pub use nidether_wallet_keys::prelude::*;
        pub use nidether_bip32::wasm::*;

    } else if #[cfg(feature = "wasm32-core")] {

        pub use nidether_addresses::{Address, Version as AddressVersion};
        pub use nidether_consensus_core::tx::{ScriptPublicKey, Transaction, TransactionInput, TransactionOutpoint, TransactionOutput};
        pub use nidether_pow::wasm::*;
        pub use nidether_txscript::wasm::*;
        pub use nidether_txscript_zk_sdk::wasm::*;

        pub mod rpc {
            //! Nidether RPC interface
            //!

            pub mod messages {
                //! Nidether RPC messages
                pub use nidether_rpc_core::model::message::*;
            }
            pub use nidether_rpc_core::api::rpc::RpcApi;
            pub use nidether_rpc_core::wasm::message::*;

            pub use nidether_wrpc_wasm::client::*;
            pub use nidether_wrpc_wasm::resolver::*;
            pub use nidether_wrpc_wasm::notify::*;
        }

        pub use nidether_consensus_wasm::*;
        pub use nidether_wallet_keys::prelude::*;
        pub use nidether_wallet_core::wasm::*;
        pub use nidether_bip32::wasm::*;

    } else if #[cfg(feature = "wasm32-rpc")] {

        pub use nidether_rpc_core::api::rpc::RpcApi;
        pub use nidether_rpc_core::wasm::message::*;
        pub use nidether_rpc_core::wasm::message::IPingRequest;
        pub use nidether_wrpc_wasm::client::*;
        pub use nidether_wrpc_wasm::resolver::*;
        pub use nidether_wrpc_wasm::notify::*;
        pub use nidether_wasm_core::types::*;

    } else if #[cfg(feature = "wasm32-keygen")] {

        pub use nidether_addresses::{Address, Version as AddressVersion};
        pub use nidether_wallet_keys::prelude::*;
        pub use nidether_wasm_core::types::*;
        pub use nidether_bip32::wasm::*;

    }
}
