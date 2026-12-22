#![allow(clippy::unwrap_used, clippy::expect_used)]

//! Интеграционные тесты governance-контуров Stage 1 (UFC-036, ADR-0012/0020,
//! инвариант #22).

use proptest::prelude::*;
use ufc_core::error::Error as CoreError;
use ufc_core::governance::{
    consensus_version_at_epoch, on_chain_signaling, valid_version_for_epoch, BlockVersion,
    GovernanceError, Ufip, INITIAL_CONSENSUS_VERSION, SIGNALING_EPOCHS, SIGNALING_THRESHOLD_BPS,
};

fn ufip(id: u64, activation_epoch: u64) -> Ufip {
    Ufip {
        id,
        hash: [u8::try_from(id % 256).unwrap(); 32],
        activation_epoch,
        description: format!("UFIP-{id}"),
    }
}

#[test]
fn version_changes_only_on_activation_epoch() {
    let ufips = vec![ufip(1, 5)];
    assert_eq!(INITIAL_CONSENSUS_VERSION, 1);
    for epoch in 0..5 {
        assert_eq!(consensus_version_at_epoch(epoch, &ufips).unwrap(), 1);
    }
    for epoch in 5..100 {
        assert_eq!(consensus_version_at_epoch(epoch, &ufips).unwrap(), 2);
    }
    assert_eq!(
        BlockVersion::at_epoch(4, &ufips).unwrap(),
        BlockVersion {
            epoch: 4,
            consensus_version: 1
        }
    );
    assert_eq!(
        BlockVersion::at_epoch(5, &ufips).unwrap(),
        BlockVersion {
            epoch: 5,
            consensus_version: 2
        }
    );
}

#[test]
fn block_knows_its_version_and_rejects_foreign_version() {
    let ufips = vec![ufip(1, 3), ufip(2, 3), ufip(3, 10)];
    assert_eq!(consensus_version_at_epoch(2, &ufips).unwrap(), 1);
    assert_eq!(consensus_version_at_epoch(3, &ufips).unwrap(), 3);
    assert_eq!(consensus_version_at_epoch(9, &ufips).unwrap(), 3);
    assert_eq!(consensus_version_at_epoch(10, &ufips).unwrap(), 4);

    assert_eq!(valid_version_for_epoch(3, 5, &ufips), Ok(()));
    assert_eq!(
        valid_version_for_epoch(2, 5, &ufips),
        Err(GovernanceError::VersionMismatch {
            epoch: 5,
            expected: 3,
            got: 2,
        })
    );
}

#[test]
fn ufip_order_does_not_affect_version() {
    let a = vec![ufip(1, 2), ufip(2, 7), ufip(3, 2)];
    let mut b = a.clone();
    b.reverse();
    for epoch in 0..=20 {
        assert_eq!(
            consensus_version_at_epoch(epoch, &a).unwrap(),
            consensus_version_at_epoch(epoch, &b).unwrap()
        );
    }
}

#[test]
fn signaling_constants_follow_adr_0020() {
    assert_eq!(SIGNALING_THRESHOLD_BPS, 7500);
    assert_eq!(SIGNALING_EPOCHS, 2);
}

#[test]
fn on_chain_signaling_is_honest_typed_stub() {
    let err = on_chain_signaling([0x11; 32], 10).unwrap_err();
    match err {
        GovernanceError::NotImplemented(CoreError::NotImplemented { issue, .. }) => {
            assert_eq!(issue, "UFC-108");
        }
        other => panic!("expected NotImplemented stub, got {other:?}"),
    }
}

proptest! {
    #[test]
    fn consensus_version_is_monotone_and_changes_only_at_activation_epochs(
        activations in prop::collection::vec(0u64..30, 0..8),
    ) {
        let ufips: Vec<Ufip> = activations
            .iter()
            .enumerate()
            .map(|(id, epoch)| ufip(id as u64, *epoch))
            .collect();
        let mut previous = consensus_version_at_epoch(0, &ufips).unwrap();
        for epoch in 1..=31 {
            let current = consensus_version_at_epoch(epoch, &ufips).unwrap();
            let at_boundary = activations.iter().filter(|e| **e == epoch).count() as u32;
            prop_assert!(current >= previous);
            prop_assert_eq!(current - previous, at_boundary);
            prop_assert_eq!(BlockVersion::at_epoch(epoch, &ufips).unwrap().consensus_version, current);
            prop_assert_eq!(valid_version_for_epoch(current, epoch, &ufips), Ok(()));
            prop_assert!(valid_version_for_epoch(current + 1, epoch, &ufips).is_err());
            previous = current;
        }
    }
}
