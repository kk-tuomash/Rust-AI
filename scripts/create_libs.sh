#!/bin/bash

# Create basic lib.rs files for all crates

declare -a CRATES=(
    "core/tools"
    "core/agents"
    "core/sessions"
    "core/permissions"
    "core/storage"
    "core/events"
    "providers/anthropic"
    "providers/openai"
    "providers/google"
    "providers/custom"
    "tools/file"
    "tools/shell"
    "tools/search"
    "tools/web"
    "tools/remote"
    "storage/sqlite"
    "storage/json"
    "utils/config"
    "utils/logging"
    "utils/metrics"
)

for crate in "${CRATES[@]}"; do
    LIB_FILE="${crate}/src/lib.rs"
    CARGO_FILE="${crate}/Cargo.toml"
    
    # Create lib.rs
    cat > "$LIB_FILE" <<EOF
//! ${crate}
//!
//! Part of Agent Nexus - The most advanced AI agent backend.
EOF

    echo "Created $LIB_FILE"
done

echo "All lib.rs files created!"
