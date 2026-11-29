<p align="center">
  <img src="docs/assets/golion.gif" alt="Golion" width="320">
</p>

<h1 align="center">🤖 Golion</h1>

<p align="center">
  <em>Many assets, countries, and markets combine into one optimization problem.</em>
</p>

---

Just as the lions unite to form one great robot, Golion combines the optimization components
of multiple assets — across countries and markets — into a single optimization problem, and
solves how storage, renewables, and thermal generators should participate.

## 🦁 What makes Golion different

Golion models how a portfolio is traded and settled, not only how each asset dispatches.

- 🏢 **BRP and BSP perimeters.** Assets are grouped the way the market sees them. A
  balance responsible party (BRP) perimeter trades the net position of its assets on
  wholesale markets and settles imbalance as a whole, so its assets can cover for each
  other. A balancing service provider (BSP) perimeter bids reserve for the assets
  certified together, and the optimizer splits each award across them. An asset belongs
  to at most one BRP but can serve several reserves. Market rules are enforced at the
  perimeter level, where bids are placed: reserve bids are whole 1 MW increments and FCR
  bids are symmetric for the perimeter, while each asset's share stays free.
- 👮‍♂️ **Hard physics, penalized positions.** Physical limits are strict constraints:
  power, state of charge, reserve headroom and energy, and cycling. Market positions are
  penalized instead: a commitment the assets cannot deliver becomes a priced imbalance or
  reserve shortage, reported in the output, rather than an infeasible problem.
- 🫐 **Multi-product wholesale bidding.** A BRP can trade several products of the same
  market at once and co-optimize them on one net position, for example 15 min, 30 min,
  and 1 h products on continuous intraday.
- 🔒 **Deliverable reserves.** Every reserve keeps the power headroom and the energy for a
  full activation over its activation window, on top of the planned dispatch. Expected
  activations count toward the rolling 24 h cycle limit.

## 🧩 Crates

- 🔩 `lib-domain` — shared units and primitives across all crates.
- 📦 `lib-contract` — serde data models defining the server's request contract.
- ⚡ `lib-optimization` — optimization models using `good_lp` with HiGHS.
- 🫙 `lib-core` — backend app state and data access repositories.
- 🌐 `web-server` — HTTP server wiring the contract and optimization logic.

## ✨ Features

- 🌍 Multi-country, multi-market participation (wholesale + ancillary services).
- 🔋 Battery storage, renewables, and gas turbines as first-class assets.
- 🧠 One combined optimization problem across every asset, country, and market.
- 📈 Linear programming with the HiGHS solver.
- 🦀 Built in Rust (2024 edition).

## 🏪 Supported markets

Countries: 🇧🇪 BE, 🇩🇪 DE, 🇪🇸 ES, 🇫🇷 FR, 🇮🇹 IT, 🇵🇹 PT. Every market is supported in all
six countries, except where flags are given.

**Wholesale**

- [x] Day-ahead (15 min, 1 h)
- [x] Intraday auctions IDA1, IDA2, IDA3 (15 min, 1 h)
- [x] Intraday continuous (15 min, 30 min, 1 h)

**Ancillary services**

- [x] FCR capacity: 🇧🇪 🇩🇪 🇫🇷
- [ ] FCR capacity: 🇪🇸 🇮🇹 🇵🇹
- [x] aFRR energy (free bids)
- [ ] aFRR capacity

## 🛠️ Prerequisites

- `bacon`
- `prek`

Install tools:

```bash
cargo install --locked bacon
cargo install prek
```

```bash
cargo install sea-orm-cli --git https://github.com/SeaQL/sea-orm --rev c453c64eb0a586299e5d7d254d092ba62c2dbd97
```
The revision `c453c64eb0a586299e5d7d254d092ba62c2dbd97` is necessary as jiff support has been merged but not yet officially released.
## 🚀 Development workflow

From the repository root:

- 📐 `make format` — run `cargo fmt`
- 🕵️ `make lint` — run Clippy across all targets and features
- 🧪 `make test` — run documentation and unit tests

For fast iteration, consider running in two separate terminals:

- 👷 `make server` — launch the server with live reload via `bacon`
- 🏗️ `make up` - launch the server and db with live reload via `docker watch`
- 🤙 `make test-client` — run the server test loop via `bacon`

## 🗄️ Database Schema Workflow

The project follows a schema oriented approach :

- Create one or multiple migrations and write the migration code
using sea_query.

```bash
make create-migration MIGRATION_NAME=migration_name
```

- Apply the migrations

```bash
make migrate
```

- Generate entities code reflecting the new database schema

```bash
make generate-entities
```

## 🧰 Useful commands

Connect to postgres database container and execute psql

```bash
make psql
```


Recreate Db

```bash
make recreate-db
```


Roll back last migration

```bash
make roll-back-last
```

Check migration status

```bash
make migrate-status
```
