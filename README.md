# Stablecoin

A Solana-based stablecoin program built with [Anchor](https://www.anchor-lang.com/) framework. It manages a custom SPL Token (Token-2022) with controlled minting, burning, and an admin-controlled pause/unpause mechanism.

## Architecture

The program defines a single `Config` PDA account storing the admin, minter, and mint addresses, along with a paused flag. Four instructions control the stablecoin lifecycle:

| Instruction | Access | Description |
|---|---|---|
| `initialize` | Admin signer | Creates the `Config` PDA and a new Token-2022 mint |
| `mint_tokens` | Minter only | Mints tokens to a destination account (fails if paused) |
| `pause_minting` / `unpause_minting` | Admin only | Toggles minting on/off |
| `burn_tokens` | Permissionless | Burns tokens via CPI to SPL Token |

## Account Structure

```
Config PDA (seeds: ["config"])
├── admin: Pubkey       // program deployer/signer
├── minter: Pubkey      // authorized to mint
├── mint: Pubkey        // Token-2022 mint address
├── paused: bool        // minting gate
├── bump: u8            // config PDA bump
└── mint_bump: u8       // mint PDA bump
```

## Prerequisites

- [Rust](https://rustup.rs/) (toolchain 1.89.0 via `rust-toolchain.toml`)
- [Solana CLI](https://docs.solanalabs.com/cli/install)
- [Anchor CLI](https://www.anchor-lang.com/docs/installation) (v1.0.2)
- [Yarn](https://yarnpkg.com/)

## Getting Started

```bash
# Install dependencies
yarn install

# Build the program
anchor build

# Run Rust tests
anchor test
# or
cargo test
```

## Linting

```bash
yarn lint       # check formatting
yarn lint:fix   # auto-fix formatting
```

## Deployment

```toml
# Anchor.toml
[programs.localnet]
stablecoin = "DxVPwvQff5mhTUxhiV72ZwCs9YMd14hZLbU3a3G9bh5N"
```

```bash
anchor deploy
```

## Program ID

`DxVPwvQff5mhTUxhiV72ZwCs9YMd14hZLbU3a3G9bh5N`

## Project Structure

```
stablecoin/
├── programs/
│   └── stablecoin/         # Anchor program
│       ├── src/
│       │   ├── lib.rs
│       │   ├── state.rs
│       │   ├── error.rs
│       │   ├── constants.rs
│       │   └── instructions/
│       │       ├── initialize.rs
│       │       ├── mint.rs
│       │       ├── pause.rs
│       │       └── burn.rs
│       └── tests/
│           └── test_initialize.rs
├── app/                    # Client app placeholder
├── migrations/
│   └── deploy.ts
├── Anchor.toml
├── Cargo.toml
└── package.json
```

## Notes

- Minting uses **Token-2022** via CPI with PDA signer seeds.
- Burning targets the **original SPL Token** program — ensure the token accounts are compatible.
- The `app/` directory is a placeholder for frontend client code.
