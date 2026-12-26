//! Closed fault projection at the unprepared checker and ridge receiver.
//! (´req:pnmap:mapping-control´)

use crate::{
    backend,
    evidence::{
        numerics::NumericError,
        primitive::{FaultAssertion, Outcome},
    },
    preparation::ridge,
};
use nrz_cas::{Exhaustion, Fault, FaultKind, InvalidCode, Location, limits::BudgetKind};

pub(super) fn invalid_codes() -> [InvalidCode; 70] {
    use InvalidCode::*;
    [
        UnsupportedCertificate,
        DecisionOptionMismatch,
        DecisionBox,
        DecisionBoundaryIntersection,
        DecisionOutsideRegion,
        DecisionIntegerRange,
        DecisionMaterializationCapacity,
        DecisionPartitionOverlap,
        DecisionPartitionOutsideDomain,
        StrictSignUnavailable,
        JacobianReadingCycle,
        JacobianFixedSource,
        JacobianDuplicateSource,
        JacobianDomain,
        ReuseKeyMismatch,
        ReadingSingular,
        ReadingNonsingularity,
        DependencyWitness,
        SelectionExpected,
        SelectionBase,
        SelectionDeclaration,
        SelectionDefinition,
        SelectionShape,
        SelectionOutOfRange,
        SelectionDuplicate,
        SelectionOrder,
        ReadingShape,
        ReadingDefinition,
        ReadingUnrelated,
        ReadingMismatch,
        SpaceRegistrationUnavailable,
        SpacePlacementUnavailable,
        AmbientSpaceAmbiguous,
        SymbolSortMismatch,
        AmbientSpaceMismatch,
        PullbackMultipleZero,
        PullbackIncompleteZeros,
        PullbackMapMismatch,
        AnalyticDisagreement,
        DistributionPointValue,
        DistributionProductUndefined,
        TestSpaceMismatch,
        UnknownTotality,
        PendingPremise,
        OverlapConflict,
        CoverageHole,
        Literal,
        ZeroDenominator,
        UndefinedPower,
        Span,
        ForeignHandle,
        Reference,
        Scope,
        Sort,
        Context,
        Policy,
        SourceConflict,
        OccurrenceParent,
        Receipt,
        Encoding,
        Rule,
        EndpointMismatch,
        ConditionMismatch,
        UnsupportedVersion,
        UnsupportedFragment,
        PolynomialFragment,
        CoefficientField,
        ZeroPolynomial,
        RefutedDomain,
        EmptyDomain,
    ]
}

pub(super) fn budget_kinds() -> [BudgetKind; 71] {
    use BudgetKind::*;
    [
        SourceBytes,
        NameBytes,
        OriginalOccurrences,
        Depth,
        Vertices,
        Edges,
        StagedVertices,
        StagedEdges,
        PayloadBytes,
        StagedPayloadBytes,
        Work,
        ArithmeticSteps,
        ComponentBits,
        IntermediateBits,
        LiteralBytes,
        DecimalExponent,
        IntegerExponent,
        PolynomialDegree,
        PolynomialVariables,
        PolynomialTerms,
        MatrixEntries,
        ConditionAtoms,
        ConditionSteps,
        MatchAttempts,
        MatchBatch,
        FrontierLabels,
        QueueEntries,
        Transitions,
        ExpansionCredits,
        PeakExpressionSize,
        ProofNodes,
        WitnessBytes,
        OutputBytes,
        DiagnosticRecords,
        ReplayWork,
        CostQuota,
        ProgressQuota,
        CaseArms,
        RegionNodes,
        RegionCells,
        RefinementPairs,
        LocalContexts,
        HypothesisDepth,
        BoundaryNodes,
        JetOrder,
        JetEntries,
        DeltaOrder,
        TestNodes,
        PairingSteps,
        PullbackZeros,
        CoefficientOps,
        DenominatorFactors,
        CoefficientMaps,
        TowerLevels,
        TowerDegree,
        TowerReductions,
        GcdSteps,
        ComponentSplits,
        OrbitPermutations,
        OrbitMembers,
        OrbitTerms,
        SymmetricSteps,
        ResolventDepth,
        ResolventDegree,
        SelectionSlots,
        SolutionBranches,
        FamilyParameters,
        SolveIdentities,
        LinearPivots,
        IsolationSteps,
        LocalBranches,
    ]
}

/// Claim: Every pinned invalid code and exhaustion kind keeps its complete payload and its distinct unprepared checker classification.
/// Removing a code from the exhaustive projection fails compilation; changing its result or payload fails the named case.
/// (´req:pnmap:mapping-control´)
/// ´claim:pnmap:mapping-faults´
/// ´test:crate:mapping-faults´
#[test]
fn mapping_faults() {
    let codes = invalid_codes();
    let unique: std::collections::BTreeSet<_> = codes.iter().map(|code| format!("{code:?}")).collect();
    assert_eq!(unique.len(), 70);
    for (index, code) in codes.into_iter().enumerate() {
        for logical_id in [None, Some(index as u64 + 1)] {
            let fault = Fault::invalid(
                code,
                Location {
                    operation: "checker-source",
                    logical_id,
                },
            );
            assert_eq!(
                backend::checker_fault(fault),
                backend::Error::InvalidCertificate(fault),
                "{code:?} {logical_id:?}"
            );
            assert_eq!(
                backend::Error::from(fault),
                backend::Error::Backend(fault),
                "construction and prepared {code:?}"
            );
        }
    }
    for budget in budget_kinds() {
        for reason in [
            Exhaustion::Limit,
            Exhaustion::ArithmeticRange,
            Exhaustion::Allocation,
            Exhaustion::Capacity,
        ] {
            for logical_id in [None, Some(93)] {
                let fault = Fault {
                    kind: FaultKind::Exhausted {
                        reason,
                        budget,
                        limit: 17,
                        needed: 19,
                    },
                    location: Location {
                        operation: "exhausted-source",
                        logical_id,
                    },
                };
                assert_eq!(
                    backend::checker_fault(fault),
                    backend::Error::Backend(fault),
                    "{budget:?} {reason:?} {logical_id:?}"
                );
                assert_eq!(
                    backend::Error::from(fault),
                    backend::Error::Backend(fault),
                    "construction and prepared {budget:?} {reason:?} {logical_id:?}"
                );
            }
        }
    }
    ridge_rows();
}

fn assertion(fault: Fault) -> FaultAssertion {
    FaultAssertion::from(fault)
}

/// The ridge receiver keeps the admitted remainder rather than reclassifying it.
/// (´tab:pnmap:ridge-mapping´)
fn ridge_rows() {
    let fault = Fault::invalid(
        InvalidCode::Rule,
        Location {
            operation: "ridge-source",
            logical_id: Some(31),
        },
    );
    assert_eq!(
        ridge::ridge_replay_error(ridge::Error::Definition),
        NumericError::RidgeDefinition
    );
    for error in [
        ridge::Error::Declaration,
        ridge::Error::Bracket,
        ridge::Error::Query,
        ridge::Error::Attachment,
        ridge::Error::Record,
    ] {
        assert_eq!(ridge::ridge_replay_error(error), NumericError::RidgeEvidence);
    }
    assert_eq!(
        ridge::ridge_replay_error(ridge::Error::Arithmetic(fault)),
        NumericError::Backend(fault)
    );
    assert_eq!(
        ridge::ridge_replay_error(ridge::Error::Numeric(backend::Error::Backend(fault))),
        NumericError::Backend(fault)
    );
    assert_eq!(
        ridge::ridge_replay_error(ridge::Error::Operational {
            query: 2,
            outcome: Outcome::Exhausted,
            fault: Some(assertion(fault))
        }),
        NumericError::RetainedFault(assertion(fault))
    );
    assert_eq!(
        ridge::ridge_replay_error(ridge::Error::Operational {
            query: 2,
            outcome: Outcome::Exhausted,
            fault: None
        }),
        NumericError::RidgeEvidence
    );
    for error in [
        backend::Error::Unsupported,
        backend::Error::InverseGain,
        backend::Error::Composition,
        backend::Error::Declaration,
        backend::Error::Schema,
        backend::Error::Resource(assertion(fault)),
        backend::Error::InvalidCertificate(fault),
    ] {
        assert_eq!(
            ridge::ridge_replay_error(ridge::Error::Numeric(error)),
            NumericError::RidgeEvidence
        );
    }
    let report = || backend::CapReport {
        bleed_squared: "1/400".into(),
        wall: "2".into(),
        method: backend::CapMethod::RationalImplication,
        records: Vec::new(),
        work: 17,
    };
    for error in [
        backend::Error::OutsideGainCap {
            report: Box::new(report()),
        },
        backend::Error::GainCapUnestablished {
            report: Box::new(report()),
        },
        backend::Error::GainCapOperational {
            outcome: Outcome::Exhausted,
            resource_fault: Some(assertion(fault)),
            report: Box::new(report()),
        },
    ] {
        assert_eq!(
            ridge::ridge_replay_error(ridge::Error::Numeric(error)),
            NumericError::RidgeEvidence
        );
    }
}
