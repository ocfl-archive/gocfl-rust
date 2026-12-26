# Extension Configuration Reference

The numbered extension structs serialize their configuration through `Extension::to_json()`. Their `Default` implementations provide the values in the tables below. JSON property names are the serialized names (for example, `tuple_size` is serialized as `tupleSize`).

These are Rust struct defaults, not embedded configuration templates: the numbered extensions in this crate do not implement `DefaultConfigProvider`, `InitializableConfig`, or `Autoconfigurable`. Deserialization also does not automatically fill omitted fields; use a default instance and update it, or provide all fields in the JSON configuration.

## Storage-root layouts

| Extension | Default configuration fields |
| --- | --- |
| `0002-flat-direct-storage-layout` | `extensionName` only |
| `0003-hash-and-id-n-tuple-storage-layout` | `digestAlgorithm: "sha256"`, `tupleSize: 3`, `numberOfTuples: 3` |
| `0004-hashed-n-tuple-storage-layout` | `digestAlgorithm: "sha256"`, `tupleSize: 3`, `numberOfTuples: 3`, `shortObjectRoot: false` |
| `0006-flat-omit-prefix-storage-layout` | `delimiter: ":"` |
| `0007-n-tuple-omit-prefix-storage-layout` | `delimiter: ":"`, `tupleSize: 3`, `numberOfTuples: 3`, `zeroPadding: "left"`, `reverseObjectRoot: false` |
| `0010-differential-n-tuple-omit-prefix-storage-layout` | `delimiter: ":"`, `tupleSegmentSizes: [2, 3, 2, 4]`, `fullIdentifierAsObjectRoot: false` |
| `0011-direct-clean-path-layout` | `maxPathnameLen: 32000`, `maxPathSegmentLen: 127`, `replacementString: ""`, `whitespaceReplacementString: ""`, `utfEncode: false`, `fallbackDigestAlgorithm: "sha512"`, `fallbackFolder: "fallback"`, `numberOfFallbackTuples: 0`, `fallbackTupleSize: 0` |
| `0012-hash-and-no-prefix-id-n-tuple-storage-layout` | `digestAlgorithm: "sha256"`, `tupleSize: 3`, `numberOfTuples: 3`, `delimiters: []` |

Every configuration also contains its `extensionName` property. The 0001 and 0009 digest extension descriptors contain only this property and do not have additional parameters.

## Example

Create a config JSON value from a default layout and customize it before writing it to a repository:

```rust
use gocfl_core::extension::Extension;
use gocfl_extensions::HashAndIdNTupleLayout;

let mut layout = HashAndIdNTupleLayout::default();
layout.tuple_size = 2;
layout.number_of_tuples = 4;
let config = layout.to_json().unwrap();
```

The resulting JSON includes `extensionName`, `digestAlgorithm`, `tupleSize`, and `numberOfTuples`. The `ExtensionManager` configuration helpers only write defaults supplied by registered `DefaultConfigProvider`s; the standard numbered layouts and digest descriptors in this crate do not provide such templates. See the [extension framework guide](../../gocfl-core/docs/extension.md) for those helpers.