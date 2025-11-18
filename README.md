# Bitcoin Vanity Address Generator

A high-performance Bitcoin vanity address generator written in Rust, optimized for maximum speed.

## Features

- **Ultra-fast generation**: Optimized to generate 600k+ addresses per second
- **Multi-threaded**: Automatically uses all available CPU cores
- **Case-insensitive search**: Finds addresses matching your desired prefix
- **Safe & secure**: Uses industry-standard cryptographic libraries
- **Size-optimized binary**: Compact executable with aggressive optimizations

## Installation

### Prerequisites

#### Installing Rust and Cargo

**Windows:**

Method 1 - Rustup (Recommended):
```powershell
# Download and run rustup-init.exe from https://rustup.rs/
# Or use PowerShell:
Invoke-WebRequest -Uri https://win.rustup.rs/x86_64 -OutFile rustup-init.exe
.\rustup-init.exe
```

Method 2 - Winget:
```powershell
winget install Rustlang.Rustup
```

Method 3 - Chocolatey:
```powershell
choco install rustup.install
```

Method 4 - Scoop:
```powershell
scoop install rustup
```

**Linux:**

Method 1 - Rustup (Recommended):
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

Method 2 - Package Managers:
```bash
# Debian/Ubuntu/Mint
sudo apt update
sudo apt install rustc cargo

# Fedora/RHEL/CentOS
sudo dnf install rust cargo

# Arch/Manjaro
sudo pacman -S rust

# openSUSE
sudo zypper install rust cargo

# Gentoo
sudo emerge dev-lang/rust

# Alpine Linux
sudo apk add rust cargo
```

Method 3 - Snap:
```bash
sudo snap install rustup --classic
```

**macOS:**

Method 1 - Rustup (Recommended):
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

Method 2 - Homebrew:
```bash
brew install rustup-init
rustup-init
```

Method 3 - MacPorts:
```bash
sudo port install rust cargo
```

**Verify Installation:**
```bash
rustc --version
cargo --version
```

**Requirements:**
- Rust toolchain 1.70 or later
- Cargo package manager (included with Rust)

### Building from Source

```powershell
# Clone the repository
git clone <repository-url>
cd rust-vanity-generator
```

**Option 1 - Using build.ps1 (Windows, Recommended):**
```powershell
.\build.ps1
```

**Option 2 - Cross-platform with inline RUSTFLAGS:**
```powershell
# Windows (PowerShell)
$env:RUSTFLAGS="-C opt-level=z -C link-arg=-s"; cargo build --release

# Linux/macOS (Bash)
RUSTFLAGS="-C opt-level=z -C link-arg=-s" cargo build --release
```

**Option 3 - Using .cargo/config.toml (persistent):**

Create `.cargo/config.toml` in the project root:
```toml
[build]
rustflags = ["-C", "opt-level=z", "-C", "link-arg=-s"]
```

Then simply run:
```bash
cargo build --release
```

**Option 4 - Standard cargo build (uses Cargo.toml optimizations only):**
```bash
cargo build --release
```

**Build Options Comparison:**

| Method | Optimizations | Binary Size | Notes |
|--------|--------------|-------------|-------|
| `build.ps1` | Full | Smallest ⭐ | Windows only |
| Inline RUSTFLAGS | Full | Smallest ⭐ | All platforms |
| `.cargo/config.toml` | Full | Smallest ⭐ | Persistent config |
| Standard cargo | Partial | Larger | LTO + strip only |

The optimized binary will be located at `target\release\bitcoin-vanity-generator.exe`

## Usage

Run the generator and enter your desired prefix when prompted:

```powershell
.\target\release\bitcoin-vanity-generator.exe
```

Example:
```
Enter desired prefix (case-insensitive): 1Love
Searching for addresses starting with '1Love'...
Using 16 threads

Found match in 12.34 seconds!
Address: 1LoveXYZ123...
Private Key (WIF): L1a2b3c4d5e6f...
Speed: 613,245 addr/s
```

## Performance

This implementation includes several optimizations:

- **Optimized batch processing**: Custom-tuned batch sizes for maximum throughput
- **Efficient Base58 encoding**: Hand-optimized encoding algorithm
- **Link-Time Optimization (LTO)**: Whole-program optimization enabled in Cargo.toml
- **Size optimization flags**: `-C opt-level=z` for smallest binary (via build.ps1 or RUSTFLAGS)
- **Symbol stripping**: Removes unnecessary debug information
- **Single codegen unit**: Better optimization at cost of longer compile time

**Optimization Layers:**
1. **Cargo.toml profile**: `lto = true`, `codegen-units = 1`, `strip = true`
2. **RUSTFLAGS** (optional): `-C opt-level=z` (size), `-C link-arg=-s` (strip symbols)

Typical performance: **600k+ addresses/second** on modern multi-core CPUs.

## Security Notes

⚠️ **Important Security Considerations**

1. **Vanity addresses are NOT more secure** than random addresses
2. Longer prefixes exponentially increase search time (each character ≈ 58x harder)
3. Always verify the full address before sending funds
4. Store private keys securely - they control access to your Bitcoin
5. Never share your private key (WIF format) with anyone

## How It Works

1. Generates random private keys using cryptographically secure RNG
2. Derives public keys using secp256k1 elliptic curve
3. Hashes public keys (SHA256 → RIPEMD160)
4. Encodes to Base58Check format (Bitcoin addresses)
5. Checks if address matches desired prefix
6. Saves matching addresses with private keys

## Dependencies

- `secp256k1` - Elliptic curve cryptography
- `sha2` - SHA-256 hashing
- `ripemd` - RIPEMD-160 hashing
- `rand` - Cryptographically secure random number generation
- `hex` - Hexadecimal encoding/decoding

## License

This project is provided as-is for educational purposes. Use at your own risk.

## Contributing

Contributions are welcome! Please feel free to submit pull requests or open issues.

## Benchmarks

Search time estimates for different prefix lengths:

| Prefix Length | Approx. Attempts | Time (@ 600k/s) |
|--------------|------------------|-----------------|
| 4 chars      | ~11 million      | ~18 seconds     |
| 5 chars      | ~656 million     | ~18 minutes     |
| 6 chars      | ~38 billion      | ~18 hours       |
| 7 chars      | ~2.2 trillion    | ~42 days        |

Note: These are statistical averages. Actual time may vary significantly.
