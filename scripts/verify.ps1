$ErrorActionPreference = 'Stop'

cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
pnpm lint
pnpm test -- --run
pnpm build
pnpm --dir apps/desktop exec playwright test
