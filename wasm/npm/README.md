# Nidether WASM SDK

An integration wrapper around [`nidether-wasm`](https://www.npmjs.com/package/nidether-wasm) module that uses [`websocket`](https://www.npmjs.com/package/websocket) W3C adaptor for WebSocket communication.

This is a Node.js module that provides bindings to the Nidether WASM SDK strictly for use in the Node.js environment. The web browser version of the SDK is available as part of official SDK releases at [https://github.com/nidethernet/rusty-nidether/releases](https://github.com/nidethernet/rusty-nidether/releases)

## Usage

Nidether NPM module exports include all WASM32 bindings.
```javascript
const nidether = require('nidether');
console.log(nidether.version());
```

## Documentation

Documentation is available at [https://nidether.aspectron.org/docs/](https://nidether.aspectron.org/docs/)


## Building from source & Examples

SDK examples as well as information on building the project from source can be found at [https://github.com/nidethernet/rusty-nidether/tree/master/wasm](https://github.com/nidethernet/rusty-nidether/tree/master/wasm)

## Releases

Official releases as well as releases for Web Browsers are available at [https://github.com/nidethernet/rusty-nidether/releases](https://github.com/nidethernet/rusty-nidether/releases).

Nightly / developer builds are available at: [https://aspectron.org/en/projects/nidether-wasm.html](https://aspectron.org/en/projects/nidether-wasm.html)

