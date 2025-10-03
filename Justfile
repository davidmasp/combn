
# Default recipe - build the project
default: build

# Build the project
build:
    cargo build

# Build the project in release mode
build-release:
    cargo build --release

# Run the project
run:
    cargo run

