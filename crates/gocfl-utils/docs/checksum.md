# Multi-Hash Stream Processing (`gocfl_utils::digest`)

The `gocfl-utils` crate provides high-performance cryptographic stream hashing utilities: `MultiDigestWriter` and `MultiDigestReader`.

---

## 1. Streaming Multi-Digest Architecture

```mermaid
flowchart LR
    Input[Data Stream In] --> MDW[MultiDigestWriter]
    
    subgraph FanOut ["Single-Pass Hashing"]
        MDW --> H1["Sha512 Hasher"]
        MDW --> H2["Sha256 Hasher"]
        MDW --> H3["Blake2b-512 Hasher"]
        MDW --> H4["Md5 Hasher"]
    end
    
    MDW --> Sink[Inner Writer / Disk File]
    
    H1 --> D1[SHA-512 Digest]
    H2 --> D2[SHA-256 Digest]
    H3 --> D3[BLAKE2b Digest]
    H4 --> D4[MD5 Digest]
```

---

## 2. Supported Digest Algorithms

| Algorithm | String ID | Family | Extension |
| :--- | :--- | :--- | :--- |
| **SHA-512** | `sha512` | SHA-2 | OCFL Core |
| **SHA-256** | `sha256` | SHA-2 | OCFL Core |
| **MD5** | `md5` | MD5 | Ext 0001 |
| **SHA-1** | `sha1` | SHA-1 | Ext 0001 |
| **BLAKE2b-512** | `blake2b-512` | BLAKE2 | Ext 0001 |
| **BLAKE2b-160/256/384** | `blake2b-160`, etc. | BLAKE2 | Ext 0009 |
| **BLAKE2s-256** | `blake2s-256` | BLAKE2 | Ext 0009 |
| **SHA-512/256** | `sha512/256` | SHA-2 | Ext 0009 |
| **SHA-3 (256/384/512)** | `sha3-256`, etc. | SHA-3 | Ext 0009 |

---

## 3. Usage Example

```rust
use gocfl_utils::{DigestAlgorithm, MultiDigestWriter};
use std::fs::File;
use std::io::Write;

let target_file = File::create("/tmp/output.dat")?;
let algos = vec![DigestAlgorithm::Sha512, DigestAlgorithm::Sha256, DigestAlgorithm::Md5];

let mut writer = MultiDigestWriter::new(target_file, &algos);
writer.write_all(b"Hello Oxford Common File Layout!")?;

let (_file, digests, bytes_written) = writer.finalize();
println!("Bytes written: {}", bytes_written);
println!("SHA-512: {}", digests.get(&DigestAlgorithm::Sha512).unwrap());
println!("SHA-256: {}", digests.get(&DigestAlgorithm::Sha256).unwrap());
```
