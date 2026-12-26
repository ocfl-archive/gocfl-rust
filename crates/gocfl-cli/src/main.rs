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
mod initconfig;
mod test_cmd;
mod version;

use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::Arc;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use filesystem_core::{LocalFileSystem, ReadOnlyFileSystem, WritableFileSystem};
use gocfl_core::extension::{ExtensionManager, StorageLayoutExtension};
use gocfl_core::object::OcflObject;
use gocfl_core::spec::{OcflVersion, User};
use gocfl_core::storageroot::StorageRoot;
use gocfl_extensions::{
    register_all_extensions, DifferentialNTupleOmitPrefixLayout, DirectCleanPathLayout,
    FlatDirectLayout, FlatOmitPrefixLayout, HashAndIdNTupleLayout, HashAndNoPrefixIdNTupleLayout,
    HashedNTupleLayout, NTupleOmitPrefixLayout, EXTENSION_0001_NAME, EXTENSION_0002_NAME,
    EXTENSION_0003_NAME, EXTENSION_0004_NAME, EXTENSION_0006_NAME, EXTENSION_0007_NAME,
    EXTENSION_0009_NAME, EXTENSION_0010_NAME, EXTENSION_0011_NAME, EXTENSION_0012_NAME,
};
use gocfl_utils::DigestAlgorithm;

#[derive(Parser, Debug)]
#[command(
    name = "gocfl",
    about = "Oxford Common File Layout (OCFL) CLI in Rust",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Initialize a new OCFL storage root
    Init {
        /// Storage root path
        #[arg(short, long)]
        root: PathBuf,

        /// OCFL specification version (1.0 or 1.1)
        #[arg(long, default_value = "1.1")]
        ocfl_version: String,

        /// Storage layout extension name (e.g. 0002-flat-direct-storage-layout, 0003-hash-and-id-n-tuple-storage-layout, etc.)
        #[arg(short, long)]
        layout: Option<String>,
    },

    /// Create a new OCFL object
    Create {
        /// Storage root path (if part of repository)
        #[arg(short, long)]
        root: Option<PathBuf>,

        /// Direct object directory path
        #[arg(long)]
        object_path: Option<PathBuf>,

        /// OCFL object identifier
        #[arg(short, long)]
        id: String,

        /// OCFL version (1.0 or 1.1)
        #[arg(long, default_value = "1.1")]
        ocfl_version: String,

        /// Digest algorithm (e.g. sha512, sha256, blake2b-512)
        #[arg(short, long, default_value = "sha512")]
        digest_algorithm: String,
    },

    /// Add files to an OCFL object and commit a new version
    Add {
        /// Storage root path (if part of repository)
        #[arg(short, long)]
        root: Option<PathBuf>,

        /// Direct object directory path
        #[arg(long)]
        object_path: Option<PathBuf>,

        /// OCFL object identifier (required if using --root)
        #[arg(short, long)]
        id: Option<String>,

        /// Single file to add in format <SOURCE_PATH>=<LOGICAL_PATH> or just <SOURCE_PATH>
        #[arg(short, long)]
        file: Vec<String>,

        /// Directory to recursively add
        #[arg(long)]
        dir: Option<PathBuf>,

        /// Target subpath prefix for files added from --dir
        #[arg(long)]
        prefix: Option<String>,

        /// Commit message
        #[arg(short, long)]
        message: Option<String>,

        /// Author name
        #[arg(long)]
        user_name: Option<String>,

        /// Author email / URI
        #[arg(long)]
        user_address: Option<String>,
    },

    /// Extract an OCFL object version to a destination directory
    Extract {
        /// Storage root path (if part of repository)
        #[arg(short, long)]
        root: Option<PathBuf>,

        /// Direct object directory path
        #[arg(long)]
        object_path: Option<PathBuf>,

        /// OCFL object identifier (required if using --root)
        #[arg(short, long)]
        id: Option<String>,

        /// Target version (e.g. v1, v2) (defaults to HEAD)
        #[arg(short, long)]
        version: Option<String>,

        /// Destination directory
        #[arg(short, long)]
        dest: PathBuf,
    },

    /// Validate an OCFL storage root or single object
    Validate {
        /// Storage root path
        #[arg(short, long)]
        root: Option<PathBuf>,

        /// Direct object directory path
        #[arg(long)]
        object_path: Option<PathBuf>,
    },

    /// Show version details and direct dependencies
    Version,

    /// Initialize gocfl configuration in TOML format and optionally extract extension templates/scripts
    Initconfig {
        /// Path to configuration folder (defaults to current directory)
        config_folder: Option<PathBuf>,

        /// Name or path of TOML config file
        #[arg(long, default_value = "gocfl.toml")]
        toml: String,

        /// Folder for extension templates
        #[arg(long, default_value = "extensions")]
        extension_folder: String,

        /// Folder for extension scripts
        #[arg(long, default_value = "scripts")]
        script_folder: String,

        /// Store all configuration options instead of minimal configuration
        #[arg(long)]
        fullconfig: bool,

        /// Extract default extension templates
        #[arg(long)]
        extensions: bool,

        /// Extract extension scripts (enables InitializableConfig::init_config)
        #[arg(long)]
        scripts: bool,

        /// Comma-separated list of storage root default extensions (use '*' for all)
        #[arg(long, value_delimiter = ',')]
        storageroot_extensions: Vec<String>,

        /// Comma-separated list of object default extensions (use '*' for all)
        #[arg(long, value_delimiter = ',')]
        object_extensions: Vec<String>,
    },

    /// Check gocfl against OCFL test fixtures
    #[command(alias = "fixtures")]
    Test {
        /// Path to OCFL test fixtures directory
        fixture_path: PathBuf,

        /// Filter to a single fixture folder name
        #[arg(short = 'p', long)]
        object_path: Option<String>,

        /// Skip content fixture create/extract tests
        #[arg(long)]
        skip_content: bool,

        /// Write a Markdown test report (in English) to the given file path
        #[arg(long)]
        report_md: Option<PathBuf>,
    },

    /// List or inspect OCFL extensions
    Extension {
        #[command(subcommand)]
        sub: ExtensionCommands,
    },
}

#[derive(Subcommand, Debug)]
enum ExtensionCommands {
    /// List all built-in extensions
    List,

    /// Show details and default config for an extension
    Info {
        /// Extension name
        #[arg(short, long)]
        name: String,
    },
}

fn build_layout_by_name(name: &str) -> Result<Arc<dyn StorageLayoutExtension>> {
    match name {
        EXTENSION_0002_NAME => Ok(Arc::new(FlatDirectLayout::new())),
        EXTENSION_0003_NAME => Ok(Arc::new(HashAndIdNTupleLayout::default())),
        EXTENSION_0004_NAME => Ok(Arc::new(HashedNTupleLayout::default())),
        EXTENSION_0006_NAME => Ok(Arc::new(FlatOmitPrefixLayout::default())),
        EXTENSION_0007_NAME => Ok(Arc::new(NTupleOmitPrefixLayout::default())),
        EXTENSION_0010_NAME => Ok(Arc::new(DifferentialNTupleOmitPrefixLayout::default())),
        EXTENSION_0011_NAME => Ok(Arc::new(DirectCleanPathLayout::default())),
        EXTENSION_0012_NAME => Ok(Arc::new(HashAndNoPrefixIdNTupleLayout::default())),
        _ => bail!("Unknown layout extension: '{}'", name),
    }
}

fn open_local_rw(path: &Path, create_if_missing: bool) -> Result<Arc<dyn WritableFileSystem>> {
    if create_if_missing && !path.exists() {
        fs::create_dir_all(path)
            .with_context(|| format!("Failed to create directory {}", path.display()))?;
    }
    let fs = LocalFileSystem::new(path)
        .with_context(|| format!("Failed to open local filesystem at {}", path.display()))?;
    Ok(Arc::new(fs))
}

fn open_local_ro_rw(
    path: &Path,
) -> Result<(Arc<dyn ReadOnlyFileSystem>, Arc<dyn WritableFileSystem>)> {
    let fs = Arc::new(
        LocalFileSystem::new(path)
            .with_context(|| format!("Failed to open local filesystem at {}", path.display()))?,
    );
    Ok((fs.clone(), fs))
}

fn open_local_ro(path: &Path) -> Result<Arc<dyn ReadOnlyFileSystem>> {
    let fs = LocalFileSystem::with_read_only(path, true)
        .with_context(|| format!("Failed to open read-only filesystem at {}", path.display()))?;
    Ok(Arc::new(fs))
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut manager = ExtensionManager::new();
    register_all_extensions(&mut manager);

    match cli.command {
        Commands::Init {
            root,
            ocfl_version,
            layout,
        } => {
            let ver = OcflVersion::from_str(&ocfl_version)?;
            let layout_ext = if let Some(ref l_name) = layout {
                Some(build_layout_by_name(l_name)?)
            } else {
                None
            };

            let write_fs = open_local_rw(&root, true)?;
            StorageRoot::init(write_fs, "", ver, layout_ext, manager)
                .with_context(|| format!("Failed to init storage root at {}", root.display()))?;

            println!("Initialized OCFL {} storage root at {}", ver, root.display());
            if let Some(l) = layout {
                println!("Configured storage layout: {}", l);
            }
        }

        Commands::Create {
            root,
            object_path,
            id,
            ocfl_version,
            digest_algorithm,
        } => {
            let algo = DigestAlgorithm::from_str(&digest_algorithm)?;
            let ver = OcflVersion::from_str(&ocfl_version)?;

            let (obj, display_path) = if let Some(r) = root {
                let (read_fs, write_fs) = open_local_ro_rw(&r)?;
                let sroot = StorageRoot::load(read_fs, Some(write_fs), "", manager)?;
                let obj = sroot.create_object(&id, algo, None)?;
                let display = r.join(obj.path());
                (obj, display)
            } else if let Some(p) = object_path {
                let write_fs = open_local_rw(&p, true)?;
                let obj = OcflObject::init(write_fs, "", id, ver, algo, None)?;
                (obj, p)
            } else {
                bail!("Must provide either --root or --object-path");
            };

            println!(
                "Created OCFL object '{}' at {}",
                obj.inventory().id,
                display_path.display()
            );
        }

        Commands::Add {
            root,
            object_path,
            id,
            file,
            dir,
            prefix,
            message,
            user_name,
            user_address,
        } => {
            let mut obj = if let Some(r) = root {
                let obj_id = id.context("--id is required when --root is specified")?;
                let (read_fs, write_fs) = open_local_ro_rw(&r)?;
                let sroot = StorageRoot::load(read_fs, Some(write_fs), "", manager)?;
                sroot.open_object(&obj_id)?
            } else if let Some(p) = object_path {
                let (read_fs, write_fs) = open_local_ro_rw(&p)?;
                OcflObject::load(read_fs, Some(write_fs), "")?
            } else {
                bail!("Must provide either --root or --object-path");
            };

            let user = user_name.map(|name| User::new(name, user_address));
            let mut builder = obj.start_version(user, message);

            for f in file {
                if let Some((src, logical)) = f.split_once('=') {
                    builder = builder.add_file(logical, PathBuf::from(src));
                } else {
                    let p = PathBuf::from(&f);
                    let fname = p
                        .file_name()
                        .context("Invalid file path")?
                        .to_string_lossy();
                    builder = builder.add_file(fname.to_string(), p);
                }
            }

            if let Some(d) = dir {
                builder = builder.add_directory(&d, prefix.as_deref())?;
            }

            let new_ver = obj.commit_version(builder)?;
            println!(
                "Committed new version {} for object '{}'",
                new_ver,
                obj.inventory().id
            );
        }

        Commands::Extract {
            root,
            object_path,
            id,
            version,
            dest,
        } => {
            let obj = if let Some(r) = root {
                let obj_id = id.context("--id is required when --root is specified")?;
                let read_fs = open_local_ro(&r)?;
                let sroot = StorageRoot::load(read_fs, None, "", manager)?;
                sroot.open_object(&obj_id)?
            } else if let Some(p) = object_path {
                let read_fs = open_local_ro(&p)?;
                OcflObject::load(read_fs, None, "")?
            } else {
                bail!("Must provide either --root or --object-path");
            };

            obj.extract(version.as_deref(), &dest)?;
            println!(
                "Extracted object '{}' ({}) to {}",
                obj.inventory().id,
                version.as_deref().unwrap_or("HEAD"),
                dest.display()
            );
        }

        Commands::Validate { root, object_path } => {
            if let Some(r) = root {
                let read_fs = open_local_ro(&r)?;
                let sroot = StorageRoot::load(read_fs, None, "", manager)?;
                let report = sroot.validate()?;
                print!("{}", report.to_string_pretty());
                if !report.is_valid() {
                    std::process::exit(1);
                }
            } else if let Some(p) = object_path {
                let read_fs = open_local_ro(&p)?;
                let obj = OcflObject::load(read_fs, None, "")?;
                let report = obj.validate()?;
                print!("{}", report.to_string_pretty());
                if !report.is_valid() {
                    std::process::exit(1);
                }
            } else {
                bail!("Must provide either --root or --object-path");
            }
        }

        Commands::Version => {
            print!("{}", version::format_version_info());
        }

        Commands::Initconfig {
            config_folder,
            toml,
            extension_folder,
            script_folder,
            fullconfig,
            extensions,
            scripts,
            storageroot_extensions,
            object_extensions,
        } => {
            initconfig::run_initconfig(
                &manager,
                initconfig::InitConfigOptions {
                    config_folder,
                    toml_file: toml,
                    extension_folder,
                    script_folder,
                    full_config: fullconfig,
                    extract_extensions: extensions,
                    extract_scripts: scripts,
                    storageroot_extensions,
                    object_extensions,
                },
            )?;
        }

        Commands::Test {
            fixture_path,
            object_path,
            skip_content,
            report_md,
        } => {
            test_cmd::run_test_command(
                &fixture_path,
                object_path.as_deref(),
                skip_content,
                report_md.as_deref(),
                &manager,
            )?;
        }

        Commands::Extension { sub } => match sub {
            ExtensionCommands::List => {
                println!("Available OCFL Extensions:\n");
                for entry in manager.registered_extensions() {
                    println!(
                        "  - [{}] {}: {}",
                        entry.scope,
                        entry.name,
                        entry.extension.description()
                    );
                }
            }

            ExtensionCommands::Info { name } => {
                let ext_opt = match name.as_str() {
                    EXTENSION_0001_NAME => Some(serde_json::to_string_pretty(&gocfl_extensions::Digest0001Extension::new())?),
                    EXTENSION_0002_NAME => Some(serde_json::to_string_pretty(&FlatDirectLayout::new())?),
                    EXTENSION_0003_NAME => Some(serde_json::to_string_pretty(&HashAndIdNTupleLayout::default())?),
                    EXTENSION_0004_NAME => Some(serde_json::to_string_pretty(&HashedNTupleLayout::default())?),
                    EXTENSION_0006_NAME => Some(serde_json::to_string_pretty(&FlatOmitPrefixLayout::default())?),
                    EXTENSION_0007_NAME => Some(serde_json::to_string_pretty(&NTupleOmitPrefixLayout::default())?),
                    EXTENSION_0009_NAME => Some(serde_json::to_string_pretty(&gocfl_extensions::Digest0009Extension::new())?),
                    EXTENSION_0010_NAME => Some(serde_json::to_string_pretty(&DifferentialNTupleOmitPrefixLayout::default())?),
                    EXTENSION_0011_NAME => Some(serde_json::to_string_pretty(&DirectCleanPathLayout::default())?),
                    EXTENSION_0012_NAME => Some(serde_json::to_string_pretty(&HashAndNoPrefixIdNTupleLayout::default())?),
                    _ => None,
                };

                if let Some(config_json) = ext_opt {
                    println!("Extension: {}\n\nDefault Configuration:\n{}", name, config_json);
                } else {
                    bail!("Unknown extension: '{}'", name);
                }
            }
        },
    }

    Ok(())
}
