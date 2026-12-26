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
pub mod digest_0001;
pub mod digest_0009;
pub mod layout_0002;
pub mod layout_0003;
pub mod layout_0004;
pub mod layout_0006;
pub mod layout_0007;
pub mod layout_0010;
pub mod layout_0011;
pub mod layout_0012;

pub use digest_0001::*;
pub use digest_0009::*;
pub use layout_0002::*;
pub use layout_0003::*;
pub use layout_0004::*;
pub use layout_0006::*;
pub use layout_0007::*;
pub use layout_0010::*;
pub use layout_0011::*;
pub use layout_0012::*;

use std::sync::Arc;
use gocfl_core::extension::{ExtensionManager, ExtensionScope};

/// Registers all standard numbered OCFL extensions and built-in manager extensions into an ExtensionManager.
pub fn register_all_extensions(manager: &mut ExtensionManager) {
    manager.register_builtins();
    manager.register_extension(ExtensionScope::Object, Arc::new(Digest0001Extension::new()));
    manager.register_extension(ExtensionScope::Object, Arc::new(Digest0009Extension::new()));
    manager.register_layout(Arc::new(FlatDirectLayout::new()));
    manager.register_layout(Arc::new(HashAndIdNTupleLayout::default()));
    manager.register_layout(Arc::new(HashedNTupleLayout::default()));
    manager.register_layout(Arc::new(FlatOmitPrefixLayout::default()));
    manager.register_layout(Arc::new(NTupleOmitPrefixLayout::default()));
    manager.register_layout(Arc::new(DifferentialNTupleOmitPrefixLayout::default()));
    manager.register_layout(Arc::new(DirectCleanPathLayout::default()));
    manager.register_layout(Arc::new(HashAndNoPrefixIdNTupleLayout::default()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use gocfl_core::extension::{DEFAULT_EXTENSION_INITIAL_NAME, DEFAULT_EXTENSION_MANAGER_NAME};

    #[test]
    fn test_register_all() {
        let mut manager = ExtensionManager::new();
        register_all_extensions(&mut manager);
        let list = manager.list_layouts();
        assert!(list.contains(&EXTENSION_0002_NAME.to_string()));
        assert!(list.contains(&EXTENSION_0003_NAME.to_string()));
        assert!(list.contains(&EXTENSION_0004_NAME.to_string()));
        assert!(list.contains(&EXTENSION_0006_NAME.to_string()));
        assert!(list.contains(&EXTENSION_0007_NAME.to_string()));
        assert!(list.contains(&EXTENSION_0010_NAME.to_string()));
        assert!(list.contains(&EXTENSION_0011_NAME.to_string()));
        assert!(list.contains(&EXTENSION_0012_NAME.to_string()));

        let unique_names: Vec<String> = manager
            .registered_unique_extensions()
            .into_iter()
            .map(|e| e.name)
            .collect();
        assert!(unique_names.contains(&DEFAULT_EXTENSION_INITIAL_NAME.to_string()));
        assert!(unique_names.contains(&DEFAULT_EXTENSION_MANAGER_NAME.to_string()));
        assert!(unique_names.contains(&EXTENSION_0001_NAME.to_string()));
        assert!(unique_names.contains(&EXTENSION_0009_NAME.to_string()));
    }
}
