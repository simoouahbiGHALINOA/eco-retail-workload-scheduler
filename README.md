# eco-retail-workload-scheduler

A deterministic retail planning library for inventory replenishment and order fulfillment.

## Features

- Calculates reorder points from average demand, lead time, safety stock, reservations, and inbound units.
- Prioritizes whole-order fulfillment by promise day, priority, then order ID.
- Reserves available stock and workload capacity as orders are scheduled; unfillable orders are deferred intact.
- Rejects ambiguous identifiers and invalid stock/order quantities.

The planner is deterministic and side-effect free: it uses the supplied snapshots and does not access a clock, network, or external system.

## Run

```powershell
cargo run
```

## Validate

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --all-targets
```

## Architecture

See [docs/architecture.md](docs/architecture.md) for the input model, planning rules, and edge-case behavior. A tailored project overview is available at [docs/index.html](docs/index.html).

The Rust library has no runtime dependencies. GitHub Actions validates formatting, lint, tests, and build. A separate Pages workflow can deploy the static `docs/` site when run by the repository owner.
