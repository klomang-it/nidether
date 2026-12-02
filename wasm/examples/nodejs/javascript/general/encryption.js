const nidether = require('../../../../nodejs/nidether');

nidether.initConsolePanicHook();

(async () => {

    let encrypted = nidether.encryptXChaCha20Poly1305("my message", "my_password");
    console.log("encrypted:", encrypted);
    let decrypted = nidether.decryptXChaCha20Poly1305(encrypted, "my_password");
    console.log("decrypted:", decrypted);

})();
