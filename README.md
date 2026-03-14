# ClawRusty

A Rust reimplementation of Captain Claw (1997) by Monolith Productions.

## Workspace Structure

```
crates/
├── wap/        — Parser for Captain Claw WAP file formats (REZ, WWD, ANI, PAL, PID)
├── engine/     — Game engine core (math, events, config, game loop)
└── clawrusty/  — Main binary entry point
```

## Building

```sh
cargo build
```

## Running Tests

```sh
cargo test
```

## Usage

```sh
# Show help
clawrusty --help

# Inspect a REZ archive
clawrusty CLAW.REZ
```

## License

GPL-3.0
