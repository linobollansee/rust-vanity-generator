# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-11-18

### Added
- Initial release of Bitcoin Vanity Address Generator
- Multi-threaded address generation using all available CPU cores
- Case-insensitive prefix matching
- Optimized batch processing (311 addresses per batch)
- Custom counter update interval (8523) for maximum performance
- Automatic result saving to `found_addresses.txt`
- Real-time performance statistics display
- PowerShell build script with size optimizations
- Cargo release profile with LTO and strip enabled

### Performance
- Achieves 600k+ addresses per second on modern hardware
- Optimized Base58 encoding algorithm
- Efficient ECDSA operations using secp256k1

### Security
- Uses cryptographically secure random number generation
- Industry-standard elliptic curve cryptography (secp256k1)
- SHA-256 and RIPEMD-160 hashing for address derivation
- WIF (Wallet Import Format) for private key output

## [Unreleased]

### Planned Features
- GPU acceleration support
- Configurable output formats
- Resume capability for long searches
- Pattern matching (regex support)
- Benchmark mode
- GUI interface
