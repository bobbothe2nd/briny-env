# `briny-env`

Provides meaningful build-time validation of feature relationships.

## Examples

in `Cargo.toml`:

```toml
[features]
default = ["cuda", "dynamic-loading"]

# backends
cuda = []
rocm = []
vulkan = []
metal = []

# loading strategies
dynamic-loading = []
static-linking = []

# runtime discovery
runtime-discovery = []
compile-time-detection = []

# optional functionality
serde = []
async = []
profiling = []
```

in `build.rs`:

```rust
use briny_env::ft::*;

// at least one backend must be selected, and multiple backends are allowed.
let backend_features = [
    "cuda",
    "rocm",
    "vulkan",
    "metal",
];

let mut errors = ce_features(
    backend_features,
    "at least one compute backend must be enabled",
)
.aggregate(aon_features(
    ["runtime-discovery", "compile-time-detection"],
    "runtime-discovery and compile-time-detection must be enabled together",
))
.emit()
.aggregate(mutex_features(
    ["dynamic-loading", "static-linking"],
    "dynamic-loading and static-linking cannot coexist",
))
.ignore();

// dynamic loading requires runtime discovery.
require_all(
    "dynamic-loading",
    ["runtime-discovery"],
    "dynamic-loading requires runtime-discovery",
);

// compile-time detection requires at least one statically linked backend.
errors.extend(require_any(
    "compile-time-detection",
    ["cuda", "rocm", "vulkan", "metal"],
    "compile-time-detection requires a compute backend",
));

// profiling requires at least one backend.
require_any(
    "profiling",
    backend_features,
    "profiling requires a compute backend",
).emit();

// async and profiling cannot be combined.
assert!(forbid(
    "async",
    ["profiling"],
    "async and profiling are incompatible",
).is_ok());

// optional integrations.
require_all(
    "serde",
    ["runtime-discovery"],
    "serde integration requires runtime-discovery",
);
```

This should never be used in practice, but it shows the API is extensive.
