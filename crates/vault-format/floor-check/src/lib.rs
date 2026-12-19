//! Test-only package. Its tests use `MyTerm-vault-format` exactly as the app will: without the
//! `insecure-test-hooks` feature. Run it on its own (`cargo nextest run -p MyTerm-vault-format-floor-check`), because a
//! workspace-wide test build unifies the feature on through the format crate's own dev-dependency.

#![forbid(unsafe_code)]
