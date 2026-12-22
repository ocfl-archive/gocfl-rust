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
use std::fs;
use std::sync::Arc;

use anyhow::Result;
use gocfl_core::extension::ExtensionManager;
use gocfl_core::spec::{OcflVersion, User};
use gocfl_core::storageroot::StorageRoot;
use gocfl_extensions::{register_all_extensions, HashAndIdNTupleLayout};
use gocfl_utils::DigestAlgorithm;
use tempfile::tempdir;

fn main() -> Result<()> {
    println!("=== gocfl-rust Example: Full OCFL Repository Workflow ===\n");

    let tmp = tempdir()?;
    let root_path = tmp.path().join("ocfl_repository");

    let mut manager = ExtensionManager::new();
    register_all_extensions(&mut manager);

    // 1. Initialize Storage Root with Extension 0003 layout
    println!("1. Initializing Storage Root with 0003-hash-and-id-n-tuple-storage-layout...");
    let layout = Arc::new(HashAndIdNTupleLayout::new("sha256", 3, 3));
    let root = StorageRoot::init(root_path.clone(), OcflVersion::V1_1, Some(layout), manager)?;
    println!("   Root initialized at: {}", root_path.display());

    // 2. Create Object 'ark:/12345/item01'
    println!("\n2. Creating OCFL object 'ark:/12345/item01'...");
    let mut object = root.create_object("ark:/12345/item01", DigestAlgorithm::Sha512, None)?;
    println!("   Object path: {}", object.path().display());

    // 3. Commit Version 1
    println!("\n3. Staging and committing Version 1...");
    let v1 = object
        .start_version(
            Some(User::new("Archivist Alice", Some("alice@example.org".to_string()))),
            Some("Initial deposit of archival collection".to_string()),
        )
        .add_bytes("metadata.xml", b"<record><title>Item 01</title></record>".to_vec())
        .add_bytes("data/document.txt", b"Archived content v1".to_vec());

    let head1 = object.commit_version(v1)?;
    println!("   Committed version: {}", head1);

    // 4. Commit Version 2
    println!("\n4. Staging and committing Version 2...");
    let v2 = object
        .start_version(
            Some(User::new("Curator Bob", Some("bob@example.org".to_string()))),
            Some("Updated document and added image".to_string()),
        )
        .add_bytes("data/document.txt", b"Archived content v2 updated".to_vec())
        .add_bytes("data/thumbnail.jpg", b"BINARY_IMAGE_DATA_V2".to_vec());

    let head2 = object.commit_version(v2)?;
    println!("   Committed version: {}", head2);

    // 5. Extract versions
    println!("\n5. Extracting versions...");
    let extract_v1_dir = tmp.path().join("extracted_v1");
    let extract_v2_dir = tmp.path().join("extracted_v2");
    object.extract(Some("v1"), &extract_v1_dir)?;
    object.extract(Some("v2"), &extract_v2_dir)?;

    println!(
        "   v1 document: {}",
        fs::read_to_string(extract_v1_dir.join("data/document.txt"))?
    );
    println!(
        "   v2 document: {}",
        fs::read_to_string(extract_v2_dir.join("data/document.txt"))?
    );

    // 6. Validate entire repository
    println!("\n6. Validating OCFL repository...");
    let report = root.validate()?;
    print!("{}", report.to_string_pretty());

    println!("=== Example completed successfully ===");
    Ok(())
}
