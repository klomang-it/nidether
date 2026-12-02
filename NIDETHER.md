# Nidether

Nidether adalah fork eksperimental dari Rusty Nidether. Parameter consensus yang diubah pada fork ini:

- Unit koin: **NID** dengan 100.000.000 senther per NID.
- Target teoritis total block subsidy: **28.300.000 NID**.
- Reward dimulai dari laju awal yang dikalibrasi terhadap target tersebut dan berkurang **5% pada setiap batas bulan berbasis DAA score**.
- Jadwal emisi menggunakan deret geometrik tak hingga. Tidak ada expiry protokol pada tahun ke-10, bulan ke-120, atau tanggal tertentu.
- DAA score tetap menjadi sumber waktu consensus. Reward hanya berubah ketika DAA-derived month index bertambah.
- Perhitungan reward menggunakan fixed-point integer deterministic agar semua node menghasilkan nilai yang sama.
- Setelah sangat banyak interval, pembulatan integer dapat membuat reward menjadi nol secara alami; ini bukan batas waktu yang ditentukan protokol.
- `MAX_SENTHER` dibatasi pada 28.300.000 NID sebagai batas nominal transaksi.

Secara matematis, jika `R0` adalah reward awal per interval dan `q = 0,95`, maka total emisi teoritisnya adalah:

```text
R0 + R0q + R0q² + ... = R0 / (1 - q) = 28.300.000 NID
```

## Genesis Nidether

Nidether memakai genesis block baru untuk mainnet, testnet, simnet, dan devnet. Masing-masing profile memiliki timestamp dan nonce unik, payload bertanda Nidether, merkle root baru, serta hash header baru. Genesis baru ini tidak kompatibel dengan node Nidether atau node fork lain yang memakai genesis dan jadwal reward berbeda.

UTXO commitment tetap merepresentasikan initial UTXO policy profile masing-masing; profile yang tidak memiliki initial UTXO memakai `EMPTY_MUHASH`. Setiap perubahan pada payload, timestamp, nonce, atau initial UTXO harus diikuti penghitungan ulang merkle root, UTXO commitment, dan hash genesis.
