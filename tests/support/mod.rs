// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

#![allow(dead_code)]

use filament_observation::{
    AdmittedStaticBundle, QualifiedSubject, StaticProducerBundle, SubjectIdentity, SubjectKind,
};

pub const ORDER_KIND: &str = "ix://agent-ix/commerce/type/Order";
pub const SHIPMENT_KIND: &str = "ix://agent-ix/commerce/type/Shipment";
pub const ORDER_SHIPMENT: &str = "ix://agent-ix/commerce/relationship/Order-shipment";
pub const ORDER_SUCCESSOR: &str = "ix://agent-ix/commerce/relationship/Order-successor";
pub const PAYMENT_ATTEMPT_KIND: &str = "ix://agent-ix/commerce/type/PaymentAttempt";
pub const REFUND_KIND: &str = "ix://agent-ix/commerce/type/Refund";
pub const ORDER_PAYMENT_ATTEMPT: &str = "ix://agent-ix/commerce/relationship/Order-paymentAttempt";
pub const ORDER_REFUND: &str = "ix://agent-ix/commerce/relationship/Order-refund";

pub fn producer() -> AdmittedStaticBundle {
    StaticProducerBundle::admit_json(include_bytes!("../fixtures/fcd-static-bundle-1.2.json"))
        .expect("the pinned FCD 1.2 fixture is admitted")
}

pub fn producer_with_bundle_identity(identity: &str) -> AdmittedStaticBundle {
    let mut document: serde_json::Value =
        serde_json::from_slice(include_bytes!("../fixtures/fcd-static-bundle-1.2.json"))
            .expect("the FCD fixture is JSON");
    document["bundleIdentity"] = identity.into();
    let mut bundle: StaticProducerBundle =
        serde_json::from_value(document).expect("the mutated fixture retains its shape");
    bundle.digest = Some(
        bundle
            .canonical_digest_selection()
            .expect("the mutated fixture has a declared canonicalization policy"),
    );
    bundle.admit().expect("the mutated FCD bundle is admitted")
}

pub fn subject(
    producer: &AdmittedStaticBundle,
    kind: impl Into<Vec<u8>>,
    identity: impl Into<Vec<u8>>,
) -> QualifiedSubject {
    QualifiedSubject::new(
        producer,
        SubjectKind::new(kind).expect("test subject kind is non-empty"),
        SubjectIdentity::new(identity).expect("test subject identity is non-empty"),
    )
}

pub fn order(producer: &AdmittedStaticBundle, identity: &str) -> QualifiedSubject {
    subject(producer, ORDER_KIND, identity)
}

pub fn shipment(producer: &AdmittedStaticBundle, identity: &str) -> QualifiedSubject {
    subject(producer, SHIPMENT_KIND, identity)
}

/// Kernel bounds and storage no test input approaches.
fn generous_kernel() -> (filament_exact::Bounds, filament_exact::StorageBudget) {
    let max = u64::from(u32::MAX);
    let limits = filament_exact::ValueLimits {
        integer_bits: max,
        decimal_digits: max,
        scale_expansion: max,
        text_input_bytes: max,
        text_scalars: max,
        normalized_scalars: max,
        unit_edges: max,
        value_occurrences: max,
    };
    (
        filament_exact::Bounds::new(limits, filament_exact::Cancel::new()),
        filament_exact::StorageBudget::new(filament_exact::StorageClass::Workspace, max),
    )
}

/// Builds a node key through the kernel's public bounded constructor.
pub fn node_key(
    package: &str,
    path: Vec<filament_exact::PathSegment>,
    ordinal: u64,
) -> Result<filament_exact::NodeKey, filament_exact::Stop> {
    let (bounds, storage) = generous_kernel();
    filament_exact::NodeKey::construct(package.to_owned(), path, ordinal, &bounds, &storage)
}

/// Builds an occurrence key through the kernel's public bounded constructors.
pub fn claim_origin(role: &str, ordinal: u64) -> filament_exact::Origin {
    let (bounds, storage) = generous_kernel();
    let role = filament_exact::Role::construct(role.to_owned(), &bounds, &storage).expect("role");
    filament_exact::Origin::construct(role, ordinal, &bounds, &storage).expect("origin")
}
