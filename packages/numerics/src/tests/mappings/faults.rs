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

/// List variants of nrz by name. A variant that nrz adds does not compile until it is listed,
/// and every listed one is put through the receivers (´arg:pnextract:remainder´).
macro_rules! every {
    ($kind:ident => $($name:ident),+ $(,)?) => {{
        let _ = |one: $kind| match one {
            $($kind::$name)|+ => (),
        };
        [$($kind::$name),+]
    }};
}

pub(super) fn invalid_codes() -> [InvalidCode; 70] {
    every![InvalidCode =>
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

/// Claim: Each pinned fault keeps its checker payload and the documented answers at the record, floor, ridge, fragment and epoch receivers.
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
            receiver_answers(fault, true);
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
        for reason in every![Exhaustion => Limit, ArithmeticRange, Allocation, Capacity] {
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
                receiver_answers(fault, false);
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
    local_answers();
    ridge_rows();
}

/// The answers here are those of the source projection before the code lists were shared.
/// (´tab:pnextract:lost-causes´)
fn receiver_answers(fault: Fault, invalid: bool) {
    use crate::evidence::{binary64, comparison, controller::v2};
    use crate::exact::value::{self, FloorComparison};
    use crate::fragments::{Error as FragmentError, scalars};

    epoch_answers(fault);
    assert_eq!(value::floor_fault(fault), FloorComparison::Indecisive);
    assert_eq!(binary64::arithmetic_fault(fault), binary64::Error::Resource);
    assert_eq!(value::comparison::arithmetic_fault(fault), comparison::Error::Resource);
    assert_eq!(v2::Error::from(fault), v2::Error::Resource);
    let number = if invalid {
        comparison::Error::Number
    } else {
        comparison::Error::Resource
    };
    assert_eq!(value::comparison::number_fault(fault), number);
    let controller = if invalid { v2::Error::Number } else { v2::Error::Resource };
    assert_eq!(v2::number_fault(fault), controller);
    let proof = if invalid {
        comparison::Error::Proof
    } else {
        comparison::Error::Resource
    };
    assert_eq!(comparison::proof_error(NumericError::Backend(fault)), proof);
    assert_eq!(comparison::proof_error(NumericError::RetainedFault(assertion(fault))), proof);
    let price = if invalid {
        NumericError::RidgeEvidence
    } else {
        NumericError::Backend(fault)
    };
    let checked = ridge::Error::Numeric(backend::checker_fault(fault));
    assert_eq!(ridge::ridge_replay_error(checked), price);

    let tag = if invalid {
        "arithmetic-invalid"
    } else {
        "arithmetic-exhausted"
    };
    assert_eq!(FragmentError::Arithmetic(fault).cause(), tag);
    assert_eq!(
        FragmentError::Numeric(NumericError::Backend(fault)).cause(),
        "numeric-backend"
    );
    assert_eq!(
        FragmentError::Numeric(NumericError::RetainedFault(assertion(fault))).cause(),
        "numeric"
    );

    let result = scalars::scalar_fault(fault);
    if matches!(
        fault.kind,
        FaultKind::Invalid(InvalidCode::Literal | InvalidCode::ZeroDenominator)
    ) {
        assert!(matches!(result, FragmentError::CanonicalNumber));
    } else {
        assert!(matches!(result, FragmentError::Arithmetic(original) if original == fault));
    }
}

/// Both halves of the epoch read a fault for themselves. Spent Work and the three size limits keep
/// a meaning for the caller, and every other fault is a failure of the backend.
/// (´dec:pninside:arithmetic´)
fn epoch_answers(fault: Fault) {
    use crate::epoch::{
        account::{Account, Limits},
        arithmetic::{producer, verifier},
        values::{Category, Exhausted, FaultKind as Answer, Operation, Origin, Place, Projection},
    };

    let budget = match fault.kind {
        FaultKind::Invalid(_) => None,
        FaultKind::Exhausted { budget, .. } => Some(budget),
    };
    let (kind, reason) = match budget {
        Some(BudgetKind::Work) => {
            let spent = Exhausted {
                category: Category::Work,
                limit: 23,
                requested: 14,
            };
            (Answer::ResourceExhausted(spent), "limit")
        }
        Some(BudgetKind::ComponentBits | BudgetKind::IntermediateBits | BudgetKind::LiteralBytes) => {
            (Answer::Unsupported, "size")
        }
        _ => (Answer::BackendFailure, "backend refusal"),
    };
    let place = Place {
        projection: Projection::Causes,
        field: "present.wall",
        row: None,
    };
    let limits = Limits {
        read: 0,
        storage: 0,
        work: 23,
    };
    for answer in [
        producer::nrz_fault(place, &Account::new(Operation::Evaluate, limits), fault, 5),
        verifier::failure(place, &Account::new(Operation::Check, limits), fault, 5),
    ] {
        assert_eq!(answer.kind, kind, "{fault:?}");
        assert_eq!(answer.reason.code(), reason, "{fault:?}");
        assert_eq!(answer.place, place, "{fault:?}");
        assert_eq!(answer.origin, Origin::Backend, "{fault:?}");
    }
}

fn local_answers() {
    use crate::evidence::comparison;
    use crate::exact::value::comparison_refused;
    use nrz_accuracy::ResourceLimit;

    assert!(!comparison_refused(Ok(1)));
    assert!(comparison_refused(Err(ResourceLimit::Attempts)));
    assert!(comparison_refused(Err(ResourceLimit::Work)));
    for error in [
        NumericError::RidgeDefinition,
        NumericError::RidgeEvidence,
        NumericError::Sign,
        NumericError::Empty,
        NumericError::Units,
        NumericError::BelowFloor,
        NumericError::Indecisive,
        NumericError::DisplayBound,
    ] {
        assert_eq!(crate::fragments::Error::Numeric(error.clone()).cause(), "numeric");
        assert_eq!(comparison::proof_error(error), comparison::Error::Proof);
    }
    for failure in [
        nrz_scalar::ArithmeticFailure::NonFinite,
        nrz_scalar::ArithmeticFailure::InvertedEndpoints,
        nrz_scalar::ArithmeticFailure::ZeroInDivisor,
        nrz_scalar::ArithmeticFailure::NegativeRoot,
        nrz_scalar::ArithmeticFailure::Overflow,
        nrz_scalar::ArithmeticFailure::InvalidLiteral,
        nrz_scalar::ArithmeticFailure::LiteralRange,
        nrz_scalar::ArithmeticFailure::ResourceLimit,
        nrz_scalar::ArithmeticFailure::LengthMismatch,
        nrz_scalar::ArithmeticFailure::UnsupportedEnvironment,
    ] {
        let error = NumericError::Scalar(failure);
        assert_eq!(crate::fragments::Error::Numeric(error.clone()).cause(), "numeric");
        assert_eq!(comparison::proof_error(error), comparison::Error::Proof);
    }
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
