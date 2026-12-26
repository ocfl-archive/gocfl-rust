# Comparison: Go (`gocfl`), Java (`gocfl-java`), and Rust (`gocfl-rust`)

This document compares the architectural paradigms, language choices, runtime characteristics, and features between the three implementations.

---

## High-Level Comparison Matrix

| Feature / Aspect | Go (`gocfl`) | Java (`gocfl-java`) | Rust (`gocfl-rust`) |
| :--- | :--- | :--- | :--- |
| **Language Target** | Go 1.22+ | Java 21+ (Virtual Threads) | Rust 2021 Edition (stable) |
| **Memory Model** | Garbage Collected | Garbage Collected (ZGC/G1) | Zero-overhead Ownership & Borrowing |
| **Concurrency Model** | Goroutines & Channels | Virtual Threads (Project Loom) | Safe threads (`std::thread`, rayon, Tokio ready) |
| **Binary Output** | Single static executable | JAR / JLink / Native (GraalVM) | Highly optimized single native binary |
| **Streaming Hashing** | `io.MultiWriter` | `ConcurrentWriter` & `MultiDigestStream` | `MultiDigestWriter` & `MultiDigestReader` |
| **JSON Serialization** | `encoding/json` | `Jackson 2.17+` | `serde` & `serde_json` (Zero-copy) |
| **Crypto Hashes** | `crypto/*` standard lib | `BouncyCastle` / `MessageDigest` | `RustCrypto` (AVX2/NEON hardware accelerated) |
| **Error Handling** | Go `error` / errors wrap | Sealed exceptions / typed results | Typed `thiserror` & `anyhow::Result` |
| **CLI Framework** | `cobra` | `picocli` | `clap` (derive-based, compile-time checked) |
| **OCFL v1.0 & v1.1** | Full Support | Full Support | Full Support |
| **Layout Extensions** | 0002, 0003, 0004, 0006, 0007, 0010, 0011, 0012 | 0002, 0003, 0004, 0006, 0007, 0010, 0011, 0012 | 0002, 0003, 0004, 0006, 0007, 0010, 0011, 0012 |
| **Digest Extensions** | 0001, 0009 | 0001, 0009 | 0001, 0009 |
| **Built-in Extensions** | `initial`, `NNNN-gocfl-extension-manager` | — | `initial`, `NNNN-gocfl-extension-manager` |
| **Config Init / Autoconfig** | `initconfig` + hooks + host probes/scripts | — | `initconfig` + `DefaultConfigProvider` / `InitializableConfig` / `Autoconfigurable` traits & hooks |
| **CLI Commands** | Full suite incl. `version`, `initconfig`, `test` | Full suite | `init`, `create`, `add`, `extract`, `validate`, `version`, `initconfig`, `test` (`fixtures`, local dirs), `extension` |

---

## Architectural Paradigms

```mermaid
graph TD
    subgraph Go ["Go (gocfl)"]
        G_IO["io.Reader / io.Writer interfaces"]
        G_STRUCT["Structs & Duck Typing"]
        G_ERR["(val, err) Tuple returns"]
    end

    subgraph Java ["Java (gocfl-java)"]
        J_IO["NIO.2 Path & Virtual FileSystems (Jimfs)"]
        J_STRUCT["Record & Sealed Interface Hierarchies"]
        J_ERR["Exception hierarchies & Status collectors"]
    end

    subgraph Rust ["Rust (gocfl-rust)"]
        R_IO["std::io::Read / Write & Path traits"]
        R_STRUCT["Enums with Payload & Strict Structs"]
        R_ERR["Result<T, OcflError> (Monadic / ?)"]
    end
```

---

## Key Performance Advantages in Rust

1. **Zero Garbage Collection Pauses**: Critical for high-throughput batch archiving of millions of files.
2. **Deterministic Resource Management**: Immediate file descriptor closing upon dropping `File` or `MultiDigestWriter`.
3. **Compile-Time Thread Safety**: `Send` and `Sync` guarantees prevent data races during parallel validation or hashing.
4. **Memory Footprint**: Extremely small resident set size (RSS), ideal for embedded or containerized environments.
