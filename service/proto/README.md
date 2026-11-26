# proto/

No `.proto` files live here. Inventory's own gRPC contracts are in
`contract.proto` (`../../../contract.proto` from here, checked out next to this
repository), under
`proto/zerpto/inventory/v1/`, and are used through the `zerpto-proto` crate:

| File | Service |
|---|---|
| `items.proto` | `Items` |
| `stock.proto` | `Stock` |
| `stock_postings.proto` | `StockPostings` |
| `warehouses.proto` | `Warehouses` |

None of them is served yet; see "To build: gRPC served to other services" in the
[README](../README.md). The health service is owned by `zerpto-core`
(`zerpto_core::grpc`). IAM's authorization call is in `contract.proto` and used
through `zerpto_core::iam`.

To serve them:

1. Add `zerpto-proto` to `Cargo.toml` with the `inventory` feature, pinned to a
   released tag that holds the inventory protos: in `[workspace.dependencies]`
   `zerpto-proto = { git = "https://github.com/zerpto/contract-proto", tag = "<tag>", features = ["inventory"] }`,
   and in `[dependencies]` `zerpto-proto = { workspace = true }`. Today the crate
   is only there through `zerpto-core`'s `iam` feature.
2. Implement the generated server traits (`zerpto_proto::inventory::v1`) in
   `src/grpc/<name>.rs`.
3. Add each service in `src/grpc/server.rs`.

Change a contract in `contract.proto` first, additive only: never reuse or
renumber fields, and a breaking change is a new `v2` package. Never copy a proto
into this repo.
