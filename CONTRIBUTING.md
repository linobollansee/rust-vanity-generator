# Contributing to Bitcoin Vanity Address Generator

Thank you for your interest in contributing! This document provides guidelines for contributing to this project.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone <your-fork-url>`
3. Create a feature branch: `git checkout -b feature/your-feature-name`
4. Make your changes
5. Test thoroughly
6. Commit with clear messages
7. Push to your fork
8. Open a Pull Request

## Development Setup

### Prerequisites

#### Installing Rust and Cargo

If you don't have Rust installed, choose any method below:

**Windows:**

Rustup (Recommended):
```powershell
winget install Rustlang.Rustup
# Or: choco install rustup.install
# Or: scoop install rustup
# Or download from: https://rustup.rs/
```

Verify: `rustc --version` and `cargo --version`

**Linux:**

Rustup (Recommended):
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

Package Managers:
```bash
# Debian/Ubuntu/Mint
sudo apt install rustc cargo

# Fedora/RHEL/CentOS  
sudo dnf install rust cargo

# Arch/Manjaro
sudo pacman -S rust

# openSUSE
sudo zypper install rust cargo

# Alpine
sudo apk add rust cargo

# Snap
sudo snap install rustup --classic
```

**macOS:**
```bash
# Homebrew
brew install rustup-init && rustup-init

# MacPorts
sudo port install rust cargo

# Or use rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

#### Installing Git

**Windows:**
```powershell
# Winget
winget install Git.Git

# Chocolatey
choco install git

# Scoop
scoop install git

# Or download: https://git-scm.com/download/win
```

**Linux:**
```bash
# Debian/Ubuntu/Mint
sudo apt install git

# Fedora/RHEL/CentOS
sudo dnf install git

# Arch/Manjaro
sudo pacman -S git

# openSUSE
sudo zypper install git

# Alpine
sudo apk add git

# Snap
sudo snap install git --classic
```

**macOS:**
```bash
# Homebrew
brew install git

# MacPorts
sudo port install git

# Xcode Command Line Tools
xcode-select --install
```

#### Additional Development Tools (Optional)

```powershell
# Install rust-analyzer for IDE support
rustup component add rust-analyzer

# Install rustfmt for code formatting
rustup component add rustfmt

# Install clippy for linting
rustup component add clippy
```

**Requirements:**
- Rust 1.70 or later
- Cargo package manager (included with Rust)
- Git version control

### Building for Development

**Debug Build (for development):**
```powershell
# Standard debug build
cargo build

# Run with debug output
cargo run

# Run tests
cargo test

# Check code formatting
cargo fmt --check

# Run clippy lints
cargo clippy -- -D warnings
```

**Optimized Release Build:**

```powershell
# Option 1: Using build.ps1 (Windows)
.\build.ps1

# Option 2: Cross-platform with inline RUSTFLAGS
# Windows (PowerShell)
$env:RUSTFLAGS="-C opt-level=z -C link-arg=-s"; cargo build --release

# Linux/macOS (Bash)
RUSTFLAGS="-C opt-level=z -C link-arg=-s" cargo build --release

# Option 3: Using .cargo/config.toml (persistent)
# Create .cargo/config.toml with:
# [build]
# rustflags = ["-C", "opt-level=z", "-C", "link-arg=-s"]
# Then run:
cargo build --release

# Option 4: Standard release (no RUSTFLAGS)
cargo build --release
```

**Note:** Options 1-3 produce the smallest binaries with full optimizations. Option 4 only uses Cargo.toml profile settings (LTO, codegen-units=1, strip).

## Code Style

- Follow Rust standard naming conventions
- Use `cargo fmt` before committing
- Address all `clippy` warnings
- Write clear, self-documenting code
- Add comments for complex algorithms

## Performance Optimization Guidelines

When optimizing performance:

1. **Benchmark first**: Use `cargo bench` or timing measurements
2. **Profile before optimizing**: Identify actual bottlenecks
3. **Document trade-offs**: Explain optimization rationale in comments
4. **Test thoroughly**: Ensure optimizations don't break correctness
5. **Measure impact**: Quantify performance improvements

### Example Optimization Documentation

```rust
// Optimized batch size: 311
// Tested values: 50, 100, 200, 311, 500, 1000
// 311 provides best balance of cache efficiency and overhead
const BATCH_SIZE: usize = 311;
```

## Testing

- Write unit tests for new functions
- Test edge cases and error conditions
- Verify cryptographic operations produce correct results
- Benchmark performance-critical code paths

## Commit Messages

Use clear, descriptive commit messages:

```
Add: Brief description of what was added
Fix: Brief description of what was fixed
Optimize: Brief description of optimization
Refactor: Brief description of refactoring
Docs: Brief description of documentation changes
```

## Pull Request Process

1. Ensure your code builds without warnings
2. Update documentation if needed
3. Add tests for new features
4. Update CHANGELOG.md with your changes
5. Provide clear PR description with:
   - What changes were made
   - Why they were made
   - Performance impact (if applicable)
   - Testing performed

## Performance Contributions

If submitting performance optimizations:

1. Include benchmark results (before/after)
2. Explain the optimization technique
3. Document any trade-offs
4. Test on multiple hardware configurations if possible

## Security Considerations

This is cryptographic software. When contributing:

- Never compromise cryptographic security for performance
- Use established cryptographic libraries
- Don't implement custom crypto primitives
- Test RNG properties and key generation
- Verify address derivation against known test vectors

## Questions?

Feel free to open an issue for:
- Feature requests
- Bug reports
- Performance suggestions
- Documentation improvements
- General questions

## Code of Conduct

- Be respectful and constructive
- Welcome newcomers
- Focus on technical merit
- Help others learn and improve

Thank you for contributing!
