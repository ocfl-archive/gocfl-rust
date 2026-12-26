/*
 * Copyright 2026 University Library Basel
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */
use std::collections::HashMap;
use std::fmt;
use std::io::{self, Read, Write};
use std::str::FromStr;

use digest::Digest;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::{Result, UtilError};

/// Supported digest algorithms in OCFL core and extensions 0001 & 0009.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DigestAlgorithm {
    // OCFL Core
    Sha512,
    Sha256,

    // Extension 0001
    Md5,
    Sha1,
    Blake2b512,

    // Extension 0009
    Blake2b160,
    Blake2b256,
    Blake2b384,
    Blake2s256,
    Sha512256,
    Sha3256,
    Sha3384,
    Sha3512,
}

impl DigestAlgorithm {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sha512 => "sha512",
            Self::Sha256 => "sha256",
            Self::Md5 => "md5",
            Self::Sha1 => "sha1",
            Self::Blake2b512 => "blake2b-512",
            Self::Blake2b160 => "blake2b-160",
            Self::Blake2b256 => "blake2b-256",
            Self::Blake2b384 => "blake2b-384",
            Self::Blake2s256 => "blake2s-256",
            Self::Sha512256 => "sha512/256",
            Self::Sha3256 => "sha3-256",
            Self::Sha3384 => "sha3-384",
            Self::Sha3512 => "sha3-512",
        }
    }

    /// Creates a hasher instance for this algorithm.
    pub fn new_hasher(&self) -> HasherInstance {
        match self {
            Self::Sha512 => HasherInstance::Sha512(sha2::Sha512::new()),
            Self::Sha256 => HasherInstance::Sha256(sha2::Sha256::new()),
            Self::Md5 => HasherInstance::Md5(md5::Md5::new()),
            Self::Sha1 => HasherInstance::Sha1(sha1::Sha1::new()),
            Self::Blake2b512 => HasherInstance::Blake2b512(blake2::Blake2b512::new()),
            Self::Blake2b160 => {
                HasherInstance::Blake2b160(blake2::Blake2b::<blake2::digest::consts::U20>::new())
            }
            Self::Blake2b256 => HasherInstance::Blake2b256(blake2::Blake2b256::new()),
            Self::Blake2b384 => {
                HasherInstance::Blake2b384(blake2::Blake2b::<blake2::digest::consts::U48>::new())
            }
            Self::Blake2s256 => HasherInstance::Blake2s256(blake2::Blake2s256::new()),
            Self::Sha512256 => HasherInstance::Sha512256(sha2::Sha512_256::new()),
            Self::Sha3256 => HasherInstance::Sha3256(sha3::Sha3_256::new()),
            Self::Sha3384 => HasherInstance::Sha3384(sha3::Sha3_384::new()),
            Self::Sha3512 => HasherInstance::Sha3512(sha3::Sha3_512::new()),
        }
    }

    /// Computes the hex digest of the given bytes directly.
    pub fn digest_bytes(&self, data: &[u8]) -> String {
        let mut hasher = self.new_hasher();
        hasher.update(data);
        hasher.finalize()
    }

    /// Computes the hex digest by reading from a reader.
    pub fn digest_reader<R: Read>(&self, mut reader: R) -> Result<String> {
        let mut hasher = self.new_hasher();
        let mut buf = [0u8; 8192];
        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
        Ok(hasher.finalize())
    }
}

impl fmt::Display for DigestAlgorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for DigestAlgorithm {
    type Err = UtilError;

    fn from_str(s: &str) -> Result<Self> {
        let normalized = s.to_ascii_lowercase();
        match normalized.as_str() {
            "sha512" | "sha-512" => Ok(Self::Sha512),
            "sha256" | "sha-256" => Ok(Self::Sha256),
            "md5" => Ok(Self::Md5),
            "sha1" | "sha-1" => Ok(Self::Sha1),
            "blake2b-512" | "blake2b_512" | "blake2b" => Ok(Self::Blake2b512),
            "blake2b-160" | "blake2b_160" => Ok(Self::Blake2b160),
            "blake2b-256" | "blake2b_256" => Ok(Self::Blake2b256),
            "blake2b-384" | "blake2b_384" => Ok(Self::Blake2b384),
            "blake2s-256" | "blake2s_256" | "blake2s" => Ok(Self::Blake2s256),
            "sha512/256" | "sha-512/256" | "sha512_256" => Ok(Self::Sha512256),
            "sha3-256" | "sha3_256" => Ok(Self::Sha3256),
            "sha3-384" | "sha3_384" => Ok(Self::Sha3384),
            "sha3-512" | "sha3_512" => Ok(Self::Sha3512),
            _ => Err(UtilError::UnsupportedDigestAlgorithm(s.to_string())),
        }
    }
}

impl Serialize for DigestAlgorithm {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for DigestAlgorithm {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Self::from_str(&s).map_err(serde::de::Error::custom)
    }
}

/// Generic wrapper around various concrete hasher types.
pub enum HasherInstance {
    Sha512(sha2::Sha512),
    Sha256(sha2::Sha256),
    Md5(md5::Md5),
    Sha1(sha1::Sha1),
    Blake2b512(blake2::Blake2b512),
    Blake2b160(blake2::Blake2b<blake2::digest::consts::U20>),
    Blake2b256(blake2::Blake2b256),
    Blake2b384(blake2::Blake2b<blake2::digest::consts::U48>),
    Blake2s256(blake2::Blake2s256),
    Sha512256(sha2::Sha512_256),
    Sha3256(sha3::Sha3_256),
    Sha3384(sha3::Sha3_384),
    Sha3512(sha3::Sha3_512),
}

impl HasherInstance {
    pub fn update(&mut self, data: &[u8]) {
        match self {
            Self::Sha512(h) => Digest::update(h, data),
            Self::Sha256(h) => Digest::update(h, data),
            Self::Md5(h) => Digest::update(h, data),
            Self::Sha1(h) => Digest::update(h, data),
            Self::Blake2b512(h) => Digest::update(h, data),
            Self::Blake2b160(h) => Digest::update(h, data),
            Self::Blake2b256(h) => Digest::update(h, data),
            Self::Blake2b384(h) => Digest::update(h, data),
            Self::Blake2s256(h) => Digest::update(h, data),
            Self::Sha512256(h) => Digest::update(h, data),
            Self::Sha3256(h) => Digest::update(h, data),
            Self::Sha3384(h) => Digest::update(h, data),
            Self::Sha3512(h) => Digest::update(h, data),
        }
    }

    pub fn finalize(self) -> String {
        match self {
            Self::Sha512(h) => hex::encode(h.finalize()),
            Self::Sha256(h) => hex::encode(h.finalize()),
            Self::Md5(h) => hex::encode(h.finalize()),
            Self::Sha1(h) => hex::encode(h.finalize()),
            Self::Blake2b512(h) => hex::encode(h.finalize()),
            Self::Blake2b160(h) => hex::encode(h.finalize()),
            Self::Blake2b256(h) => hex::encode(h.finalize()),
            Self::Blake2b384(h) => hex::encode(h.finalize()),
            Self::Blake2s256(h) => hex::encode(h.finalize()),
            Self::Sha512256(h) => hex::encode(h.finalize()),
            Self::Sha3256(h) => hex::encode(h.finalize()),
            Self::Sha3384(h) => hex::encode(h.finalize()),
            Self::Sha3512(h) => hex::encode(h.finalize()),
        }
    }
}

/// A writer wrapper that calculates multiple cryptographic digests concurrently while writing to an inner stream.
pub struct MultiDigestWriter<W: Write> {
    inner: W,
    hashers: HashMap<DigestAlgorithm, HasherInstance>,
    bytes_written: u64,
}

impl<W: Write> MultiDigestWriter<W> {
    pub fn new(inner: W, algorithms: &[DigestAlgorithm]) -> Self {
        let mut hashers = HashMap::new();
        for &algo in algorithms {
            hashers.insert(algo, algo.new_hasher());
        }
        Self {
            inner,
            hashers,
            bytes_written: 0,
        }
    }

    pub fn bytes_written(&self) -> u64 {
        self.bytes_written
    }

    /// Finalizes all hashers and returns the computed digests along with the inner writer.
    pub fn finalize(self) -> (W, HashMap<DigestAlgorithm, String>, u64) {
        let mut results = HashMap::new();
        for (algo, hasher) in self.hashers {
            results.insert(algo, hasher.finalize());
        }
        (self.inner, results, self.bytes_written)
    }
}

impl<W: Write> Write for MultiDigestWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.inner.write(buf)?;
        if n > 0 {
            let written_bytes = &buf[..n];
            for hasher in self.hashers.values_mut() {
                hasher.update(written_bytes);
            }
            self.bytes_written += n as u64;
        }
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// A reader wrapper that calculates multiple cryptographic digests concurrently while reading from an inner stream.
pub struct MultiDigestReader<R: Read> {
    inner: R,
    hashers: HashMap<DigestAlgorithm, HasherInstance>,
    bytes_read: u64,
}

impl<R: Read> MultiDigestReader<R> {
    pub fn new(inner: R, algorithms: &[DigestAlgorithm]) -> Self {
        let mut hashers = HashMap::new();
        for &algo in algorithms {
            hashers.insert(algo, algo.new_hasher());
        }
        Self {
            inner,
            hashers,
            bytes_read: 0,
        }
    }

    pub fn bytes_read(&self) -> u64 {
        self.bytes_read
    }

    /// Finalizes all hashers and returns the computed digests along with the inner reader.
    pub fn finalize(self) -> (R, HashMap<DigestAlgorithm, String>, u64) {
        let mut results = HashMap::new();
        for (algo, hasher) in self.hashers {
            results.insert(algo, hasher.finalize());
        }
        (self.inner, results, self.bytes_read)
    }
}

impl<R: Read> Read for MultiDigestReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        if n > 0 {
            let read_bytes = &buf[..n];
            for hasher in self.hashers.values_mut() {
                hasher.update(read_bytes);
            }
            self.bytes_read += n as u64;
        }
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sha512_and_sha256() {
        let data = b"hello ocfl";
        let sha256 = DigestAlgorithm::Sha256.digest_bytes(data);
        let sha512 = DigestAlgorithm::Sha512.digest_bytes(data);

        assert_eq!(
            sha256,
            "5fc92df080826181692e69c95fc080106109103acc838da8ddaf13d99129f7a4"
        );
        assert_eq!(sha512.len(), 128);
    }

    #[test]
    fn test_multi_digest_writer() {
        let mut sink = Vec::new();
        let mut writer = MultiDigestWriter::new(
            &mut sink,
            &[
                DigestAlgorithm::Sha256,
                DigestAlgorithm::Sha512,
                DigestAlgorithm::Md5,
            ],
        );
        writer.write_all(b"hello ").unwrap();
        writer.write_all(b"ocfl").unwrap();
        let (_, digests, bytes_written) = writer.finalize();

        assert_eq!(bytes_written, 10);
        assert_eq!(
            digests.get(&DigestAlgorithm::Sha256).unwrap(),
            "5fc92df080826181692e69c95fc080106109103acc838da8ddaf13d99129f7a4"
        );
        assert!(digests.contains_key(&DigestAlgorithm::Md5));
        assert!(digests.contains_key(&DigestAlgorithm::Sha512));
    }

    #[test]
    fn test_all_algorithms_digest() {
        let algorithms = [
            DigestAlgorithm::Sha512,
            DigestAlgorithm::Sha256,
            DigestAlgorithm::Md5,
            DigestAlgorithm::Sha1,
            DigestAlgorithm::Blake2b512,
            DigestAlgorithm::Blake2b160,
            DigestAlgorithm::Blake2b256,
            DigestAlgorithm::Blake2b384,
            DigestAlgorithm::Blake2s256,
            DigestAlgorithm::Sha512256,
            DigestAlgorithm::Sha3256,
            DigestAlgorithm::Sha3384,
            DigestAlgorithm::Sha3512,
        ];

        for algo in algorithms {
            let digest = algo.digest_bytes(b"test data");
            assert!(!digest.is_empty());
        }
    }

    #[test]
    fn test_blake2b_variable_output_sizes() {
        let data = b"abc";

        assert_eq!(DigestAlgorithm::Blake2b160.digest_bytes(data).len(), 40);
        assert_eq!(
            DigestAlgorithm::Blake2b256.digest_bytes(data),
            "bddd813c634239723171ef3fee98579b94964e3bb1cb3e427262c8c068d52319"
        );
        assert_eq!(DigestAlgorithm::Blake2b384.digest_bytes(data).len(), 96);
    }
}
