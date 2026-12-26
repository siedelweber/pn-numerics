//! Source field positions and refusal controls (´tab:pnmap:fragments´).
//! (´tab:pnmap:additional-controls´) (´req:pnmap:mapping-control´)
use super::faults::{budget_kinds, invalid_codes};
use super::{ComparisonLimits, NumericContext};
use crate::exact::value::{
    Literal, NumericError,
    units::{BurnAmount, BurnPerAction, Numeraire, RecordingEventCost, UnitCost},
};
use crate::fragments::scalars::Exactly;
use crate::fragments::{
    Error,
    scalars::scalar_fault,
    wire::{Context, Wire},
};
use nrz_cas::{
    Exhaustion, Fault, FaultKind, InvalidCode, Location,
    enclosure::*,
    limits::{Budget, BudgetKind, BudgetUsage, Limits},
};
use pn_cbor_serde::{Array, Map, Value};
use std::collections::BTreeMap;

fn array(items: impl IntoIterator<Item = Value>) -> Value {
    Value::Array(Array::new(items))
}
fn text(x: impl std::fmt::Display + Copy) -> Value {
    Value::Text(format!("{x}").into())
}
fn tag(n: u64) -> Value {
    array([Value::Unsigned(n)])
}

fn check<T: Wire + std::fmt::Debug + PartialEq>(c: &mut Context<'_>, item: &T, expected: Value) {
    assert_eq!(c.write(item).unwrap(), expected, "{item:?}");
    assert_eq!(&c.read::<T>(&expected).unwrap(), item, "{item:?}");
    if let Value::Array(values) = expected {
        let mut fields = values.as_slice().to_vec();
        fields.push(Value::Null);
        assert!(matches!(c.read::<T>(&array(fields)), Err(Error::Shape)));
        for index in 0..values.as_slice().len() {
            let mut short = values.as_slice().to_vec();
            short.remove(index);
            assert!(c.read::<T>(&array(short)).is_err(), "{item:?} {index}");
        }
    }
}

fn tags<T: Wire + std::fmt::Debug + PartialEq>(c: &mut Context<'_>, entries: &[T]) {
    for (index, item) in entries.iter().enumerate() {
        check(c, item, tag(u64::try_from(index).unwrap()));
    }
    for value in [
        Value::Null,
        array([]),
        array([text(0)]),
        tag(entries.len() as u64),
        tag(u64::MAX),
    ] {
        assert!(matches!(c.read::<T>(&value), Err(Error::Shape)));
    }
}

fn context(numeric: &mut crate::exact::value::NumericContext) -> Context<'_> {
    Context {
        numeric,
        arithmetic: Budget::new(Limits::default()).unwrap(),
    }
}

/// Claim: The consumer tags, exhausted payload and scalar pair refusal survive independent challenges.
/// (´req:pnmap:mapping-control´)
/// ´claim:pnmap:mapping-fault-tags´
/// ´test:crate:mapping-fault-tags´
#[test]
fn mapping_fault_tags() {
    let mut numeric = super::context();
    let c = &mut context(&mut numeric);
    let reasons = [
        Exhaustion::Limit,
        Exhaustion::ArithmeticRange,
        Exhaustion::Allocation,
        Exhaustion::Capacity,
    ];
    tags(c, &reasons);
    tags(c, &invalid_codes());
    tags(c, &budget_kinds());
    for (index, code) in invalid_codes().into_iter().enumerate() {
        let fault = Fault::invalid(
            code,
            Location {
                operation: "parse",
                logical_id: Some(0),
            },
        );
        match code {
            InvalidCode::Literal | InvalidCode::ZeroDenominator => assert!(matches!(scalar_fault(fault), Error::CanonicalNumber)),
            _ => assert!(matches!(scalar_fault(fault), Error::Arithmetic(got) if got == fault)),
        }
        check(
            c,
            &fault.kind,
            array([Value::Unsigned(0), tag(u64::try_from(index).unwrap())]),
        );
    }
    for (index, reason) in reasons.into_iter().enumerate() {
        let fault = Fault {
            kind: FaultKind::Exhausted {
                reason,
                budget: BudgetKind::Work,
                limit: 17,
                needed: 19,
            },
            location: Location {
                operation: "check",
                logical_id: None,
            },
        };
        assert!(matches!(scalar_fault(fault), Error::Arithmetic(got) if got == fault));
        check(
            c,
            &fault.kind,
            array([
                Value::Unsigned(1),
                tag(u64::try_from(index).unwrap()),
                tag(10),
                text(17),
                text(19),
            ]),
        );
    }
    assert!(matches!(c.read::<FaultKind>(&tag(2)), Err(Error::Shape)));
}

fn pair(n: i64, d: i64) -> Value {
    array([text(n), text(d)])
}

fn rational(n: i64) -> nrz_cas::Rational {
    nrz_cas::Rational::parse(&n.to_string(), &mut Budget::new(Limits::default()).unwrap()).unwrap()
}
fn interval(n: i64) -> Interval {
    Interval::new(rational(n), rational(n + 1), &mut Budget::new(Limits::default()).unwrap()).unwrap()
}
fn bounds(n: i64) -> Value {
    array([pair(n, 1), pair(n + 1, 1)])
}

fn log_endpoint(n: i64) -> LogEndpoint {
    let series = |base| LogSeries {
        terms: u32::try_from(base).unwrap(),
        sum: interval(base + 1),
        power: interval(base + 3),
        tail: interval(base + 5),
    };
    LogEndpoint {
        exponent: -n,
        mantissa: rational(n + 1),
        argument: rational(n + 2),
        reduced: series(n + 3),
        two: series(n + 10),
    }
}
fn log_fields(n: i64) -> Value {
    let series = |a: i64| array([text(a), bounds(a + 1), bounds(a + 3), bounds(a + 5)]);
    array([text(-n), pair(n + 1, 1), pair(n + 2, 1), series(n + 3), series(n + 10)])
}
fn exp_endpoint(n: i64) -> ExpEndpoint {
    ExpEndpoint {
        squarings: u32::try_from(n).unwrap(),
        argument: rational(n + 1),
        series: ExpSeries {
            degree: u32::try_from(n + 2).unwrap(),
            sum: interval(n + 3),
            omitted: interval(n + 5),
            tail: interval(n + 7),
        },
    }
}
fn exp_fields(n: i64) -> Value {
    array([
        text(n),
        pair(n + 1, 1),
        array([text(n + 2), bounds(n + 3), bounds(n + 5), bounds(n + 7)]),
    ])
}

fn certificate() -> EnclosureCertificate {
    EnclosureCertificate {
        law: EnclosureLaw::PositivePower,
        version: 1,
        scope: vec![0, 255],
        grid: 4,
        presentation: 5,
        records: vec![interval(6), interval(8)],
        logarithms: vec![LogEvidence {
            record: 10,
            lower: log_endpoint(11),
            upper: log_endpoint(30),
        }],
        exponentials: vec![ExpEvidence {
            record: 50,
            lower: exp_endpoint(51),
            upper: exp_endpoint(61),
        }],
        powers: vec![PowerEvidence {
            record: 71,
            route: PowerRoute::Dyadic,
            roots: vec![interval(72)],
            logarithm: Some(interval(74)),
        }],
        derivatives: vec![DerivativeEvidence {
            record: 76,
            first: 77,
            coordinate: "axis".into(),
            steps: vec![DerivativeStep {
                rule: DerivativeRule::Difference,
                bound: interval(78),
            }],
        }],
    }
}
fn certificate_fields() -> Value {
    array([
        tag(6),
        text(1),
        Value::Bytes(vec![0, 255].into()),
        text(4),
        text(5),
        array([bounds(6), bounds(8)]),
        array([array([text(10), log_fields(11), log_fields(30)])]),
        array([array([text(50), exp_fields(51), exp_fields(61)])]),
        array([array([text(71), tag(1), array([bounds(72)]), bounds(74)])]),
        array([array([
            text(76),
            text(77),
            text("axis"),
            array([array([tag(5), bounds(78)])]),
        ])]),
    ])
}

/// Claim: Distinct field positions and fixed variant numbers expose directional transpositions.
/// (´dec:pnmap:fragments´)
/// ´claim:pnmap:mapping-fields´
/// ´test:crate:mapping-fields´
#[test]
fn mapping_fields() {
    use DerivativeRule::*;
    use EnclosureLaw::*;
    let mut numeric = super::context();
    let c = &mut context(&mut numeric);
    tags(
        c,
        &[
            RationalInclusion,
            RootGrid,
            LogAtanh,
            ExpTaylor,
            SigmoidCompose,
            TanhCompose,
            PositivePower,
            SmoothDerivative,
            ClampGeneralized,
        ],
    );
    tags(
        c,
        &[
            UndecidedReason::Straddle,
            UndecidedReason::WidthLimit,
            UndecidedReason::WorkExhausted,
            UndecidedReason::DomainBoundary,
        ],
    );
    tags(c, &[PowerRoute::Integer, PowerRoute::Dyadic, PowerRoute::LogExp]);
    tags(
        c,
        &[
            Constant,
            Coordinate,
            Parameter,
            Negate,
            Sum,
            Difference,
            Product,
            Quotient,
            Exponential,
            Logarithm,
            Sigmoid,
            Tanh,
            Power,
            Root,
            ClampConstant,
            ClampResponsive,
            ClampJoin,
        ],
    );
    check(c, &certificate(), certificate_fields());
    check(
        c,
        &RefinementPolicy {
            version: 1,
            precision: 2,
            grid_ceiling: 3,
            rounds: 4,
            reduction_ceiling: 5,
            term_ceiling: 6,
            checking_work: 7,
        },
        array((1..=7).map(text)),
    );
    check(c, &log_endpoint(11), log_fields(11));
    check(c, &exp_endpoint(51), exp_fields(51));
    check(c, &interval(3), bounds(3));
    check(c, &Option::<Interval>::None, Value::Null);
    check(c, &(String::from("a"), String::from("b")), array([text("a"), text("b")]));
    check(c, &vec![0_u8, 1, 255], Value::Bytes(vec![0, 1, 255].into()));
    assert!(matches!(c.read::<u32>(&text("01")), Err(Error::CanonicalNumber)));
    assert!(matches!(c.read::<u32>(&text("4294967296")), Err(Error::Range)));
    assert!(matches!(c.read::<u8>(&text(256)), Err(Error::Range)));
    assert!(matches!(c.read::<Vec<u8>>(&array([])), Err(Error::Shape)));
    assert!(matches!(
        c.read::<Interval>(&array([pair(3, 1), pair(2, 1)])),
        Err(Error::Arithmetic(_))
    ));
    for v in [pair(1, 0), pair(2, 4), pair(1, -2), array([text("x"), text(3)])] {
        assert!(matches!(c.read::<nrz_cas::Rational>(&v), Err(Error::CanonicalNumber)));
    }
    assert!(matches!(c.read::<u64>(&text("18446744073709551616")), Err(Error::Range)));
    assert!(matches!(c.read::<String>(&Value::Null), Err(Error::Shape)));
    assert!(matches!(c.read::<[u32; 2]>(&array([text(1)])), Err(Error::Shape)));
    assert!(matches!(
        c.read::<(String, String)>(&array([text(1), text(2), text(3)])),
        Err(Error::Shape)
    ));
    assert!(matches!(
        c.read::<UnitCost>(&array([pair(1, 2), text(""), text("burn"), text("t")])),
        Err(Error::Numeric(crate::exact::value::NumericError::Empty))
    ));
    assert!(matches!(
        c.read::<UnitCost>(&array([pair(-1, 2), text("USD"), text("burn"), text("t")])),
        Err(Error::Numeric(crate::exact::value::NumericError::Sign))
    ));
    check_limits(c);
    check_usage(c);
    exact_defects(c);
}

fn exact_defects(c: &mut Context<'_>) {
    let mut exacts = BTreeMap::new();
    exacts.insert("key".to_string(), "2/4".to_string());
    let expected = Value::Map(pn_cbor_serde::Map::new([(text("key"), array([text("2/4"), pair(1, 2)]))]).unwrap());
    assert_eq!(c.write(&Exactly(exacts.clone())).unwrap(), expected);
    assert_eq!(c.read::<Exactly<BTreeMap<String, String>>>(&expected).unwrap().0, exacts);
    let literal = array([text("1"), pair(2, 1)]);
    assert!(matches!(
        c.read::<crate::exact::value::Literal>(&literal),
        Err(Error::CanonicalNumber)
    ));
}
fn check_limits(c: &mut Context<'_>) {
    check(
        c,
        &Limits {
            source_bytes: 1,
            name_bytes: 2,
            original_occurrences: 3,
            depth: 4,
            vertices: 5,
            edges: 6,
            staged_vertices: 7,
            staged_edges: 8,
            payload_bytes: 9,
            staged_payload_bytes: 10,
            work: 11,
            arithmetic_steps: 12,
            component_bits: 13,
            intermediate_bits: 14,
            literal_bytes: 15,
            decimal_exponent: 16,
            integer_exponent: 17,
            polynomial_degree: 18,
            polynomial_variables: 19,
            polynomial_terms: 20,
            matrix_entries: 21,
            condition_atoms: 22,
            condition_steps: 23,
            match_attempts: 24,
            match_batch: 25,
            frontier_labels: 26,
            queue_entries: 27,
            transitions: 28,
            expansion_credits: 29,
            peak_expression_size: 30,
            proof_nodes: 31,
            witness_bytes: 32,
            output_bytes: 33,
            diagnostic_records: 34,
            replay_work: 35,
            cost_quota: 36,
            progress_quota: 37,
            case_arms: 38,
            region_nodes: 39,
            region_cells: 40,
            refinement_pairs: 41,
            local_contexts: 42,
            hypothesis_depth: 43,
            boundary_nodes: 44,
            jet_order: 45,
            jet_entries: 46,
            delta_order: 47,
            test_nodes: 48,
            pairing_steps: 49,
            pullback_zeros: 50,
            coefficient_ops: 51,
            denominator_factors: 52,
            coefficient_maps: 53,
            tower_levels: 54,
            tower_degree: 55,
            tower_reductions: 56,
            gcd_steps: 57,
            component_splits: 58,
            orbit_permutations: 59,
            orbit_members: 60,
            orbit_terms: 61,
            symmetric_steps: 62,
            resolvent_depth: 63,
            resolvent_degree: 64,
            selection_slots: 65,
            solution_branches: 66,
            family_parameters: 67,
            solve_identities: 68,
            linear_pivots: 69,
            isolation_steps: 70,
            local_branches: 71,
        },
        array((1..=71).map(text)),
    );
}
fn check_usage(c: &mut Context<'_>) {
    check(
        c,
        &BudgetUsage {
            work: 1,
            arithmetic_steps: 2,
            condition_steps: 3,
            case_arms: 4,
            region_nodes: 5,
            region_cells: 6,
            refinement_pairs: 7,
            local_contexts: 8,
            hypothesis_depth: 9,
            boundary_nodes: 10,
            jet_order: 11,
            jet_entries: 12,
            delta_order: 13,
            test_nodes: 14,
            pairing_steps: 15,
            pullback_zeros: 16,
            coefficient_ops: 17,
            denominator_factors: 18,
            coefficient_maps: 19,
            tower_levels: 20,
            tower_degree: 21,
            tower_reductions: 22,
            gcd_steps: 23,
            component_splits: 24,
            orbit_permutations: 25,
            orbit_members: 26,
            orbit_terms: 27,
            symmetric_steps: 28,
            resolvent_depth: 29,
            resolvent_degree: 30,
            selection_slots: 31,
            solution_branches: 32,
            family_parameters: 33,
            solve_identities: 34,
            linear_pivots: 35,
            isolation_steps: 36,
            local_branches: 37,
        },
        array((1..=37).map(text)),
    );
}

/// Run the named test again in a process of its own, where nothing has been registered yet, and answer whether this is that process.
fn alone(name: &str) -> bool {
    if std::env::var_os("PN_FRAGMENT_CHILD").is_some() {
        return true;
    }
    let path = format!("tests::mappings::fragments::{name}");
    let run = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", path.as_str(), "--nocapture"])
        .env("PN_FRAGMENT_CHILD", "1")
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success() && log.contains("1 passed"),
        "{log} {}",
        String::from_utf8_lossy(&run.stderr)
    );
    false
}

/// Claim: The first silent operation contributes no process interest and the enclosing report still reaches a scoped observer.
/// A missing level hint raises the cold maximum and an unscoped exact conversion reveals the supplied spelling.
/// (´dec:pniface:observations´) (´cav:pnmap:interest´)
/// ´test:crate:fragment-level´
#[test]
fn fragment_level() {
    use tracing::level_filters::LevelFilter;
    if !alone("fragment_level") {
        return;
    }
    let before = LevelFilter::current();
    let mut numeric = super::context();
    let c = &mut context(&mut numeric);
    let sample = Exactly("1234567/9".to_owned());
    let stored = c.write(&sample).unwrap();
    let after = LevelFilter::current();
    let levels = format!("LEVEL {before:?} {after:?}");
    assert_eq!(before, LevelFilter::OFF);
    assert_eq!(after, before, "{levels}");
    let sink = Capture::default();
    tracing::subscriber::with_default(sink.clone(), || {
        assert_eq!(c.read::<Exactly<String>>(&stored).unwrap(), sample);
        assert_eq!(c.write(&sample).unwrap(), stored);
        tracing::info!("neighbour");
    });
    let reports = sink.0.lock().unwrap();
    assert_eq!(reports.len(), 3);
    assert!(reports[0].contains("fragment.read"));
    assert!(reports[1].contains("fragment.write"));
    assert!(reports[2].contains("neighbour"));
    assert!(reports.iter().all(|line| !line.contains("1234567")));
}

/// A consumer's subscriber that asks for information and nothing below it.
struct Informed(Capture);
impl tracing::Subscriber for Informed {
    fn max_level_hint(&self) -> Option<tracing::level_filters::LevelFilter> {
        Some(tracing::level_filters::LevelFilter::INFO)
    }
    fn enabled(&self, a: &tracing::Metadata<'_>) -> bool {
        self.0.enabled(a)
    }
    fn new_span(&self, a: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        self.0.new_span(a)
    }
    fn record(&self, id: &tracing::span::Id, a: &tracing::span::Record<'_>) {
        self.0.record(id, a);
    }
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn event(&self, a: &tracing::Event<'_>) {
        self.0.event(a);
    }
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
}

/// Claim: A global subscriber installed before the first conversion keeps its level and receives each outcome once, without contents.
/// A receiver without a level hint raises the maximum to the finest level, and an unscoped conversion reveals the supplied spelling.
/// (´dec:pniface:observations´) (´cav:pnmap:interest´)
/// ´test:crate:fragment-level-beside-a-global-subscriber´
#[test]
fn fragment_level_beside_a_global_subscriber() {
    use tracing::level_filters::LevelFilter;
    if !alone("fragment_level_beside_a_global_subscriber") {
        return;
    }
    let sink = Capture::default();
    tracing::subscriber::set_global_default(Informed(sink.clone())).unwrap();
    assert_eq!(LevelFilter::current(), LevelFilter::INFO);
    let mut numeric = super::context();
    let c = &mut context(&mut numeric);
    // Preparing the two allowances reports for itself, before any conversion.
    sink.0.lock().unwrap().clear();
    let sample = Exactly("1234567/9".to_owned());
    let stored = c.write(&sample).unwrap();
    assert_eq!(LevelFilter::current(), LevelFilter::INFO);
    assert_eq!(c.read::<Exactly<String>>(&stored).unwrap(), sample);
    tracing::info!("neighbour");
    let reports = sink.0.lock().unwrap();
    assert_eq!(reports.len(), 3);
    assert!(reports[0].contains("fragment.write"));
    assert!(reports[1].contains("fragment.read"));
    assert!(reports[2].contains("neighbour"));
    assert!(reports.iter().all(|line| !line.contains("1234567")));
}

#[derive(Default, Clone)]
struct Capture(std::sync::Arc<std::sync::Mutex<Vec<String>>>);

impl Capture {
    fn record_fields(&self, record: impl FnOnce(&mut dyn tracing::field::Visit)) {
        let mut fields = String::new();
        record(&mut |field: &tracing::field::Field, value: &dyn std::fmt::Debug| {
            use std::fmt::Write;
            write!(fields, " {}={value:?}", field.name()).unwrap();
        });
        self.0.lock().unwrap().push(fields);
    }
}
impl tracing::Subscriber for Capture {
    fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, a: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        self.record_fields(|fields| a.record(fields));
        tracing::span::Id::from_u64(1)
    }
    fn record(&self, _: &tracing::span::Id, a: &tracing::span::Record<'_>) {
        self.record_fields(|fields| a.record(fields));
    }
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn event(&self, a: &tracing::Event<'_>) {
        self.record_fields(|fields| a.record(fields));
    }
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
}

fn observe(defect: bool) -> (Value, u64, u64) {
    let mut numeric = super::context();
    let mut c = context(&mut numeric);
    // The consumer builds the inputs before observation begins. The array constructor itself reports its arguments.
    let (price, rejected) = tracing::dispatcher::with_default(&tracing::Dispatch::none(), || {
        let price = array([pair(17, 3), text("secret-marker"), text("burn"), text("terms")]);
        let rejected = array([pair(23, 5), text("a"), text("b"), text("c"), price.clone()]);
        (price, rejected)
    });
    let item = c.read::<UnitCost>(&price).unwrap();
    let output = c.write(&item).unwrap();
    assert!(matches!(c.read::<UnitCost>(&rejected), Err(Error::Shape)));
    if defect {
        tracing::info!(leaked=?rejected);
    }
    tracing::info!("unrelated");
    (
        output,
        c.arithmetic.usage().arithmetic_steps,
        c.numeric.budget.usage().arithmetic_steps,
    )
}

/// Claim: Nested terms cannot escape the read, write or refusal scope while the enclosing outcome stays visible.
/// (´dec:pniface:observations´) (´verif:pnmap:fragment-observation´)
/// ´claim:pnmap:fragment-observation´
/// ´test:crate:fragment-observation´
#[test]
fn fragment_observation() {
    let capture = Capture::default();
    let result = tracing::subscriber::with_default(capture.clone(), || {
        // A silent first visit shares the same call sites as a simultaneous independent conversion.
        let silent = tracing::dispatcher::with_default(&tracing::Dispatch::none(), || observe(false));
        let visible = observe(false);
        assert_eq!(silent, visible);
        visible
    });
    let reports = capture.0.lock().unwrap().clone();
    assert_eq!(result, observe(false));
    assert_eq!(result.1, 43);
    assert_eq!(result.2, 14);
    assert!(!reports.iter().any(|row| row.contains("secret-marker")));
    let at = reports
        .iter()
        .position(|line| line.contains("fragment.read"))
        .unwrap_or_else(|| {
            panic!("no read event in {} reports", reports.len());
        });
    let scoped = &reports[at..];
    assert_eq!(scoped.len(), 4);
    for (row, (operation, outcome, cause, doc, numeric)) in scoped.iter().zip([
        ("fragment.read", "completed", "none", 14, 14),
        ("fragment.write", "completed", "none", 28, 14),
        ("fragment.read", "refused", "shape", 43, 14),
    ]) {
        for field in [
            format!("operation={operation:?}"),
            format!("outcome={outcome:?}"),
            format!("cause={cause:?}"),
            format!("document_steps={doc}"),
            format!("numeric_steps={numeric}"),
        ] {
            assert!(row.contains(&field), "{row}");
        }
    }
    assert!(scoped[3].contains("unrelated"));
    tracing::subscriber::with_default(capture.clone(), || observe(true));
    assert!(capture.0.lock().unwrap().iter().any(|row| row.contains("secret-marker")));
}

fn prices() -> [Value; 2] {
    [
        array([pair(17, 3), text("USD"), text("burn"), text("terms")]),
        array([pair(19, 7), text("EUR"), text("fee")]),
    ]
}
fn exercise(document: u64, numeric: u64, malformed: bool) -> (Result<(), Error>, u64, u64) {
    let allowance = |arithmetic_steps| Limits {
        arithmetic_steps,
        ..Limits::default()
    };
    let mut numbers = NumericContext::new(allowance(numeric), ComparisonLimits::new(100, 100)).unwrap();
    let mut c = Context {
        numeric: &mut numbers,
        arithmetic: Budget::new(allowance(document)).unwrap(),
    };
    let [a, b] = prices();
    let result = (|| {
        drop(c.read::<UnitCost>(&a)?);
        drop(c.read::<RecordingEventCost>(&b)?);
        if malformed {
            drop(c.read::<UnitCost>(&array([pair(23, 5), text("D"), text("U")]))?);
        } else {
            drop(c.read::<UnitCost>(&a)?);
        }
        drop(c.read::<RecordingEventCost>(&b)?);
        Ok(())
    })();
    (
        result,
        c.arithmetic.usage().arithmetic_steps,
        c.numeric.budget.usage().arithmetic_steps,
    )
}

/// Claim: Consumer refusal follows structural preservation at the checker and schema boundaries.
/// (´dec:pnmap:fragments´) (´dec:pnmap:profile´)
/// ´claim:pnmap:fragment-refusals´
/// ´test:crate:fragment-refusals´
#[test]
fn fragment_refusals() {
    let source = super::ridge_evidence();
    let record = source
        .record
        .queries
        .iter()
        .find(|r| r.evidence.attachment.is_some())
        .unwrap();
    let mut supplied = record.evidence.attachment.clone().unwrap();
    let mut procedure = source.procedure.core();
    procedure.enclosure.as_mut().unwrap().refinement.precision = record.precision;
    let replay =
        |attachment: &crate::evidence::primitive::Attachment| crate::backend::replay(&procedure, &record.query, attachment, None);
    assert!(replay(&supplied).is_ok());
    let mut numeric = super::context();
    let c = &mut context(&mut numeric);
    supplied.certificate.version = 999;
    let raw = c.write(&supplied.certificate).unwrap();
    supplied.certificate = c.read(&raw).unwrap();
    assert!(matches!(
        replay(&supplied),
        Err(crate::backend::Error::InvalidCertificate(Fault {
            kind: FaultKind::Invalid(InvalidCode::UnsupportedVersion),
            ..
        }))
    ));
    supplied.schemas[0].name = "unknown".into();
    assert!(matches!(replay(&supplied), Err(crate::backend::Error::Schema)));
}

/// Claim: Two pre-spent allowances reach distinct fault owners and retain spent arithmetic after rejection.
/// (´cond:pnmap:ledgers´)
/// ´claim:pnmap:mapping-ledgers´
/// ´test:crate:mapping-ledgers´
#[test]
fn mapping_ledgers() {
    let (ok, a, b) = exercise(58, 58, false);
    ok.unwrap();
    assert_eq!((a, b), (58, 58));
    let (doc, a, b) = exercise(57, 58, false);
    assert_eq!((a, b), (57, 43));
    let (num, a, b) = exercise(58, 57, false);
    assert_eq!((a, b), (58, 57));
    let expected = FaultKind::Exhausted {
        reason: Exhaustion::Limit,
        budget: BudgetKind::ArithmeticSteps,
        limit: 57,
        needed: 58,
    };
    assert!(matches!(doc,Err(Error::Arithmetic(f)) if f.kind==expected && f.location.operation=="rational formatting"));
    assert!(
        matches!(num,Err(Error::Numeric(crate::exact::value::NumericError::Backend(f))) if f.kind==expected && f.location.operation=="rational formatting")
    );
    let (failed, a, b) = exercise(58, 58, true);
    assert!(matches!(failed, Err(Error::Shape)));
    assert_eq!((a, b), (44, 29));
}

fn retained<T: Wire>(c: &mut Context<'_>, bytes: &[u8]) -> T {
    let source = Value::from_canonical_bytes(bytes).unwrap();
    let item = c.read::<T>(&source).unwrap();
    assert_eq!(c.write(&item).unwrap().to_canonical_bytes(), bytes);
    item
}

/// Claim: Source fields are consumed without granting the carrier semantic authority.
/// (´dec:pnmap:fragments´) (´inv:extraction:reasonable-transfer´)
/// ´claim:pnmap:mapping-retained-records´
/// ´test:crate:mapping-retained-records´
#[test]
fn mapping_retained_records() {
    let mut numeric = super::context();
    let c = &mut context(&mut numeric);
    assert_eq!(retained::<EnclosureLaw>(c, LAW), EnclosureLaw::PositivePower);
    assert_eq!(retained::<EnclosureCertificate>(c, CERT), certificate());
    assert_eq!(
        retained::<BudgetUsage>(c, USAGE),
        BudgetUsage {
            work: 31,
            arithmetic_steps: 32,
            ..BudgetUsage::default()
        }
    );
    assert_eq!(retained::<Limits>(c, LIMITS), Limits::default());
    let kind = retained::<FaultKind>(c, FAULT);
    assert_eq!(
        kind,
        FaultKind::Exhausted {
            reason: Exhaustion::Limit,
            budget: BudgetKind::Work,
            limit: 17,
            needed: 19
        }
    );
    for (bytes, expected_id) in [(ABSENT, None), (ZERO, Some(0)), (PRESENT, Some(93))] {
        let value = Value::from_canonical_bytes(bytes).unwrap();
        let Value::Array(fields) = value else {
            panic!("source assertion shape")
        };
        let [reason, operation, logical_id] = fields.as_slice() else {
            panic!("source assertion length")
        };
        let actual = crate::evidence::primitive::FaultAssertion {
            kind: c.read(reason).unwrap(),
            operation: c.read(operation).unwrap(),
            logical_id: c.read(logical_id).unwrap(),
        };
        assert_eq!(c.write(&actual.kind).unwrap(), *reason);
        assert_eq!(actual.kind, kind);
        assert_eq!(actual.operation, "checker");
        assert_eq!(actual.logical_id, expected_id);
    }
    assert_eq!(retained::<UnitCost>(c, PRICE).disclosure(), ("17/3", "USD", "burn", "terms"));
    assert_eq!(retained::<RecordingEventCost>(c, EVENT).disclosure(), ("19/7", "EUR", "fee"));
    let mut other = certificate();
    other.version = 999;
    let raw = c.write(&other).unwrap();
    assert_eq!(c.read::<EnclosureCertificate>(&raw).unwrap().version, 999);
}

/// A key that folds case, so that two spellings can name one key.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Folded(String);
impl Wire for Folded {
    fn write(&self, c: &mut Context<'_>) -> Result<Value, Error> {
        self.0.to_lowercase().write(c)
    }
    fn read(v: &Value, c: &mut Context<'_>) -> Result<Self, Error> {
        Ok(Self(String::read(v, c)?.to_lowercase()))
    }
}

fn owner_refusal<T: Wire + std::fmt::Debug>(c: &mut Context<'_>, value: &Value) -> NumericError {
    match c.read::<T>(value) {
        Err(Error::Numeric(error)) => error,
        other => panic!("{other:?}"),
    }
}

/// Each dimensioned scalar keeps its spelling, pair, name and unit in place and passes on the first refusal of its owner.
/// Failure disproves a stored position, or which of several faults is refused first.
/// (´dec:pnmap:fragments´) (´req:pnmap:mapping-control´) (´rule:practice:focused-floor´)
/// ´test:crate:scalar-fields-keep-their-places-and-refusals´
#[test]
fn scalar_fields_keep_their_places_and_refusals() {
    let mut numeric = super::context();
    let source = numeric.literal("14/6").unwrap();
    let reduced = numeric.literal("7/3").unwrap();
    let amount = numeric.burn(&reduced, "burn").unwrap();
    let action = numeric.burn_per_action(&reduced, "burn").unwrap();
    let declared = numeric.numeraire("nu", &action).unwrap();
    let event = numeric.recording_cost(&reduced, "EUR", "fee").unwrap();
    let c = &mut context(&mut numeric);
    let named = |exact: Value, unit: &str| array([exact, text(unit)]);
    check(c, &source, array([text("14/6"), pair(7, 3)]));
    assert_eq!(retained::<Literal>(c, LITERAL_INPUT), source);
    assert_eq!(retained::<BurnAmount>(c, AMOUNT_INPUT), amount);
    assert_eq!(retained::<BurnPerAction>(c, ACTION_INPUT), action);
    assert_eq!(retained::<Numeraire>(c, NUMERAIRE_INPUT), declared);
    assert_eq!(retained::<Exactly<String>>(c, EXACT_INPUT).0, "14/6");
    check(c, &amount, named(pair(7, 3), "burn"));
    check(c, &action, named(pair(7, 3), "burn"));
    check(c, &declared, array([text("nu"), named(pair(7, 3), "burn")]));
    check(c, &event, array([pair(7, 3), text("EUR"), text("fee")]));
    for (unit, expected) in [("burn", NumericError::Sign), ("", NumericError::Empty)] {
        let value = named(pair(-7, 3), unit);
        assert_eq!(owner_refusal::<BurnAmount>(c, &value), expected);
        assert_eq!(owner_refusal::<BurnPerAction>(c, &value), expected);
    }
    for (name, expected) in [("nu", NumericError::Sign), ("", NumericError::Empty)] {
        let value = array([text(name), named(pair(0, 1), "burn")]);
        assert_eq!(owner_refusal::<Numeraire>(c, &value), expected);
    }
    let free = array([pair(0, 1), text(""), text("burn"), text("terms")]);
    assert_eq!(owner_refusal::<UnitCost>(c, &free), NumericError::Sign);
    for (n, expected) in [(-7, NumericError::Sign), (7, NumericError::Empty)] {
        let value = array([pair(n, 3), text(""), text("fee")]);
        assert_eq!(owner_refusal::<RecordingEventCost>(c, &value), expected);
    }
    // The pair's form comes first, then a trailing field, and only then the source spelling.
    let unread = array([text("x"), pair(2, 4), Value::Null]);
    assert!(matches!(c.read::<Literal>(&unread), Err(Error::CanonicalNumber)));
    let unread = array([text("x"), pair(1, 2), Value::Null]);
    assert!(matches!(c.read::<Literal>(&unread), Err(Error::Shape)));
    let unread = array([text("x"), pair(1, 2)]);
    assert!(matches!(owner_refusal::<Literal>(c, &unread), NumericError::Backend(_)));
}

/// Exact text keeps its source spelling beside the reduced pair in optional, repeated and keyed fields.
/// Failure disproves a stored position, the checked order of the keys, the refusal of a repeated key, or which fault is refused first.
/// (´dec:pnmap:fragments´) (´req:pnmap:value-construction´) (´rule:practice:focused-floor´)
/// ´test:crate:exact-text-keeps-its-spelling-and-key-order´
#[test]
fn exact_text_keeps_its_spelling_and_key_order() {
    let mut numeric = super::context();
    let c = &mut context(&mut numeric);
    let [half, third] = ["2/4", "3/9"].map(str::to_owned);
    let (first, second) = (array([text("2/4"), pair(1, 2)]), array([text("3/9"), pair(1, 3)]));
    check(c, &Exactly(Some(half.clone())), first.clone());
    check(c, &Exactly(None::<String>), Value::Null);
    let list = Exactly(vec![half.clone(), third.clone()]);
    let stored = array([first.clone(), second.clone()]);
    assert_eq!(c.write(&list).unwrap(), stored);
    assert_eq!(c.read::<Exactly<Vec<String>>>(&stored).unwrap(), list);
    assert!(matches!(c.read::<Exactly<Vec<String>>>(&Value::Null), Err(Error::Shape)));
    assert!(matches!(
        c.read::<Exactly<BTreeMap<String, String>>>(&stored),
        Err(Error::Shape)
    ));
    // The shorter key stands first in the stored order, unlike in the order of the text.
    let keyed = Exactly(BTreeMap::from([
        ("aa".to_owned(), half.clone()),
        ("b".to_owned(), third.clone()),
    ]));
    let entries = Map::new([(text("b"), second.clone()), (text("aa"), first.clone())]).unwrap();
    check(c, &keyed, Value::Map(entries));
    let twins = Exactly(BTreeMap::from([
        (Folded("Key".to_owned()), half),
        (Folded("key".to_owned()), third),
    ]));
    assert!(matches!(c.write(&twins), Err(Error::Order)));
    let twins = Value::Map(Map::new([(text("Key"), first), (text("key"), second)]).unwrap());
    assert!(matches!(
        c.read::<Exactly<BTreeMap<Folded, String>>>(&twins),
        Err(Error::Order)
    ));
    // The pair's form comes first, then the source spelling, their equality, and only then a trailing field.
    let mut refuse = |source: &str, n: i64, d: i64| {
        let value = array([text(source), pair(n, d), Value::Null]);
        c.read::<Exactly<String>>(&value).unwrap_err()
    };
    assert!(matches!(refuse("x", 2, 4), Error::CanonicalNumber));
    assert!(matches!(refuse("x", 1, 2), Error::Arithmetic(_)));
    assert!(matches!(refuse("2/4", 1, 3), Error::CanonicalNumber));
    assert!(matches!(refuse("2/4", 1, 2), Error::Shape));
}

/// Checking a spelling spends the document allowance; only a rebuilt carrier spends the numeric one.
/// Failure disproves which allowance a scalar conversion charges. One parse and spelling of 17/3 costs the 14 steps of the source.
/// (´cond:pnmap:ledgers´) (´rec:pnmap:report-scope´) (´rule:practice:focused-floor´)
/// ´test:crate:scalar-spelling-spends-the-document-allowance´
#[test]
fn scalar_spelling_spends_the_document_allowance() {
    fn spent(c: &Context<'_>) -> (u64, u64) {
        (
            c.arithmetic.usage().arithmetic_steps,
            c.numeric.budget.usage().arithmetic_steps,
        )
    }
    let mut numeric = super::context();
    let c = &mut context(&mut numeric);
    let stored = array([text("17/3"), pair(17, 3)]);
    let exact = c.read::<Exactly<String>>(&stored).unwrap();
    assert_eq!(spent(c), (28, 0));
    c.write(&exact).unwrap();
    assert_eq!(spent(c), (42, 0));
    let literal = c.read::<Literal>(&stored).unwrap();
    assert_eq!(spent(c), (56, 14));
    c.write(&literal).unwrap();
    assert_eq!(spent(c), (70, 14));
    let stored = array([text("nu"), array([pair(17, 3), text("burn")])]);
    let declared = c.read::<Numeraire>(&stored).unwrap();
    assert_eq!(spent(c), (84, 28));
    c.write(&declared).unwrap();
    assert_eq!(spent(c), (98, 28));
    let extra = array([text("17/3"), pair(17, 3), Value::Null]);
    assert!(matches!(c.read::<Literal>(&extra), Err(Error::Shape)));
    assert_eq!(spent(c), (112, 28));
}

/// Read once under a capturing subscriber and compare its whole output with the one expected report.
fn reported<T: Wire>(value: &Value, (document, numeric): (u64, u64), cause: &str) {
    let allowance = |arithmetic_steps| Limits {
        arithmetic_steps,
        ..Limits::default()
    };
    let mut numbers = NumericContext::new(allowance(numeric), ComparisonLimits::new(100, 100)).unwrap();
    let mut c = Context {
        numeric: &mut numbers,
        arithmetic: Budget::new(allowance(document)).unwrap(),
    };
    let capture = Capture::default();
    let completed = tracing::subscriber::with_default(capture.clone(), || c.read::<T>(value).is_ok());
    let outcome = if completed { "completed" } else { "refused" };
    let (first, second) = (c.arithmetic.usage(), c.numeric.budget.usage());
    let totals = format!(
        "document_steps={} numeric_steps={} document_work={} numeric_work={}",
        first.arithmetic_steps, second.arithmetic_steps, first.work, second.work
    );
    let report = format!(" operation=\"fragment.read\" outcome={outcome:?} cause={cause:?} {totals}");
    assert_eq!(*capture.0.lock().unwrap(), [report]);
}

/// Every category of refusal reports its own cause, both running totals and nothing else.
/// Failure disproves a cause name, the place of a total, or that a conversion emits this one report with only these fields.
/// (´verif:pnmap:fragment-observation´) (´dec:pniface:observations´) (´rule:practice:focused-floor´)
/// ´test:crate:fragment-reports-name-each-refusal´
#[test]
fn fragment_reports_name_each_refusal() {
    // Register the silent receiver and the call site before the first capture (´cav:pnmap:interest´).
    let mut numeric = super::context();
    assert!(context(&mut numeric).read::<String>(&Value::Null).is_err());
    let ample = (1000, 1000);
    let price = |unit: &str| array([pair(17, 3), text("USD"), text(unit), text("terms")]);
    let half = array([text("2/4"), pair(1, 2)]);
    let twins = Value::Map(Map::new([(text("Key"), half.clone()), (text("key"), half)]).unwrap());
    reported::<UnitCost>(&price("burn"), ample, "none");
    reported::<UnitCost>(&Value::Null, ample, "shape");
    reported::<u32>(&text("4294967296"), ample, "range");
    reported::<u32>(&text("01"), ample, "canonical-number");
    reported::<Exactly<BTreeMap<Folded, String>>>(&twins, ample, "order");
    reported::<Exactly<String>>(&array([text("x"), pair(1, 2)]), ample, "arithmetic-invalid");
    reported::<UnitCost>(&price("burn"), (13, 1000), "arithmetic-exhausted");
    reported::<UnitCost>(&price("burn"), (1000, 13), "numeric-backend");
    reported::<UnitCost>(&price(""), ample, "numeric");
}

/// Deep nesting, overlong numerals and noncanonical integers end in an ordinary refusal.
/// Failure disproves the refusal's category, or shows recursion over supplied depth.
/// (´dec:pnadmit:comments´) (´rule:practice:focused-floor´)
/// ´test:crate:deep-and-overlong-input-refuses´
#[test]
fn deep_and_overlong_input_refuses() {
    let mut numeric = super::context();
    let c = &mut context(&mut numeric);
    let long = "9".repeat(300);
    check(c, &u128::MAX, text(u128::MAX));
    check(c, &i64::MIN, text(i64::MIN));
    check(c, &usize::MAX, text(usize::MAX));
    for value in ["", " 1", long.as_str()] {
        assert!(matches!(c.read::<i64>(&text(value)), Err(Error::Range)));
        assert!(matches!(c.read::<u128>(&text(value)), Err(Error::Range)));
        assert!(matches!(c.read::<usize>(&text(value)), Err(Error::Range)));
    }
    for value in ["-0", "+1", "01"] {
        assert!(matches!(c.read::<i64>(&text(value)), Err(Error::CanonicalNumber)));
    }
    assert_eq!(c.arithmetic.usage().arithmetic_steps, 0);
    let overlong = array([text(long.as_str()), text(1)]);
    assert!(matches!(
        c.read::<nrz_cas::Rational>(&overlong),
        Err(Error::Arithmetic(Fault {
            kind: FaultKind::Exhausted { .. },
            ..
        }))
    ));
    let mut nested = Value::Null;
    for _ in 0..100_000 {
        nested = array([nested]);
    }
    assert!(matches!(c.read::<UnitCost>(&nested), Err(Error::Shape)));
    assert!(matches!(c.read::<EnclosureCertificate>(&nested), Err(Error::Shape)));
    assert!(matches!(c.read::<Exactly<Vec<String>>>(&nested), Err(Error::Shape)));
}

// Independent consumer writes in scalar_capture (´rec:pnmap:retained-inputs´).
const LITERAL_INPUT: &[u8] = &[130, 100, 49, 52, 47, 54, 130, 97, 55, 97, 51];
const AMOUNT_INPUT: &[u8] = &[130, 130, 97, 55, 97, 51, 100, 98, 117, 114, 110];
const ACTION_INPUT: &[u8] = &[130, 130, 97, 55, 97, 51, 100, 98, 117, 114, 110];
const NUMERAIRE_INPUT: &[u8] = &[130, 98, 110, 117, 130, 130, 97, 55, 97, 51, 100, 98, 117, 114, 110];
const EXACT_INPUT: &[u8] = &[130, 100, 49, 52, 47, 54, 130, 97, 55, 97, 51];

const ABSENT: &[u8] = &[
    131, 133, 1, 129, 0, 129, 10, 98, 49, 55, 98, 49, 57, 103, 99, 104, 101, 99, 107, 101, 114, 246,
];
const ZERO: &[u8] = &[
    131, 133, 1, 129, 0, 129, 10, 98, 49, 55, 98, 49, 57, 103, 99, 104, 101, 99, 107, 101, 114, 97, 48,
];
const PRESENT: &[u8] = &[
    131, 133, 1, 129, 0, 129, 10, 98, 49, 55, 98, 49, 57, 103, 99, 104, 101, 99, 107, 101, 114, 98, 57, 51,
];
const CERT: &[u8] = &[
    138, 129, 6, 97, 49, 66, 0, 255, 97, 52, 97, 53, 130, 130, 130, 97, 54, 97, 49, 130, 97, 55, 97, 49, 130, 130, 97, 56, 97,
    49, 130, 97, 57, 97, 49, 129, 131, 98, 49, 48, 133, 99, 45, 49, 49, 130, 98, 49, 50, 97, 49, 130, 98, 49, 51, 97, 49, 132,
    98, 49, 52, 130, 130, 98, 49, 53, 97, 49, 130, 98, 49, 54, 97, 49, 130, 130, 98, 49, 55, 97, 49, 130, 98, 49, 56, 97, 49,
    130, 130, 98, 49, 57, 97, 49, 130, 98, 50, 48, 97, 49, 132, 98, 50, 49, 130, 130, 98, 50, 50, 97, 49, 130, 98, 50, 51, 97,
    49, 130, 130, 98, 50, 52, 97, 49, 130, 98, 50, 53, 97, 49, 130, 130, 98, 50, 54, 97, 49, 130, 98, 50, 55, 97, 49, 133, 99,
    45, 51, 48, 130, 98, 51, 49, 97, 49, 130, 98, 51, 50, 97, 49, 132, 98, 51, 51, 130, 130, 98, 51, 52, 97, 49, 130, 98, 51, 53,
    97, 49, 130, 130, 98, 51, 54, 97, 49, 130, 98, 51, 55, 97, 49, 130, 130, 98, 51, 56, 97, 49, 130, 98, 51, 57, 97, 49, 132,
    98, 52, 48, 130, 130, 98, 52, 49, 97, 49, 130, 98, 52, 50, 97, 49, 130, 130, 98, 52, 51, 97, 49, 130, 98, 52, 52, 97, 49,
    130, 130, 98, 52, 53, 97, 49, 130, 98, 52, 54, 97, 49, 129, 131, 98, 53, 48, 131, 98, 53, 49, 130, 98, 53, 50, 97, 49, 132,
    98, 53, 51, 130, 130, 98, 53, 52, 97, 49, 130, 98, 53, 53, 97, 49, 130, 130, 98, 53, 54, 97, 49, 130, 98, 53, 55, 97, 49,
    130, 130, 98, 53, 56, 97, 49, 130, 98, 53, 57, 97, 49, 131, 98, 54, 49, 130, 98, 54, 50, 97, 49, 132, 98, 54, 51, 130, 130,
    98, 54, 52, 97, 49, 130, 98, 54, 53, 97, 49, 130, 130, 98, 54, 54, 97, 49, 130, 98, 54, 55, 97, 49, 130, 130, 98, 54, 56, 97,
    49, 130, 98, 54, 57, 97, 49, 129, 132, 98, 55, 49, 129, 1, 129, 130, 130, 98, 55, 50, 97, 49, 130, 98, 55, 51, 97, 49, 130,
    130, 98, 55, 52, 97, 49, 130, 98, 55, 53, 97, 49, 129, 132, 98, 55, 54, 98, 55, 55, 100, 97, 120, 105, 115, 129, 130, 129, 5,
    130, 130, 98, 55, 56, 97, 49, 130, 98, 55, 57, 97, 49,
];
const LAW: &[u8] = &[129, 6];
const FAULT: &[u8] = &[133, 1, 129, 0, 129, 10, 98, 49, 55, 98, 49, 57];
const LIMITS: &[u8] = &[
    152, 71, 102, 50, 54, 50, 49, 52, 52, 99, 50, 53, 54, 101, 49, 48, 48, 48, 48, 99, 49, 50, 56, 101, 53, 48, 48, 48, 48, 102,
    50, 48, 48, 48, 48, 48, 101, 53, 48, 48, 48, 48, 102, 50, 48, 48, 48, 48, 48, 104, 49, 54, 55, 55, 55, 50, 49, 54, 104, 49,
    54, 55, 55, 55, 50, 49, 54, 103, 50, 48, 48, 48, 48, 48, 48, 102, 53, 48, 48, 48, 48, 48, 100, 52, 48, 57, 54, 100, 56, 49,
    57, 50, 99, 50, 53, 54, 99, 49, 50, 56, 99, 50, 53, 54, 98, 54, 52, 98, 49, 54, 100, 52, 48, 57, 54, 100, 52, 48, 57, 54, 99,
    50, 53, 54, 102, 49, 48, 48, 48, 48, 48, 101, 53, 48, 48, 48, 48, 98, 51, 50, 100, 56, 49, 57, 50, 101, 49, 54, 51, 56, 52,
    101, 50, 48, 48, 48, 48, 101, 50, 48, 48, 48, 48, 101, 53, 48, 48, 48, 48, 101, 50, 48, 48, 48, 48, 103, 49, 48, 52, 56, 53,
    55, 54, 103, 49, 48, 52, 56, 53, 55, 54, 99, 49, 50, 56, 103, 50, 48, 48, 48, 48, 48, 48, 97, 52, 97, 49, 99, 50, 53, 54,
    100, 50, 48, 52, 56, 99, 50, 53, 54, 100, 52, 48, 57, 54, 99, 49, 50, 56, 98, 51, 50, 99, 49, 50, 56, 97, 56, 100, 52, 48,
    57, 54, 97, 56, 99, 50, 53, 54, 100, 52, 48, 57, 54, 98, 54, 52, 103, 50, 48, 48, 48, 48, 48, 48, 99, 50, 53, 54, 99, 50, 53,
    54, 97, 56, 99, 50, 53, 54, 102, 49, 48, 48, 48, 48, 48, 102, 49, 48, 48, 48, 48, 48, 99, 49, 50, 56, 101, 52, 48, 51, 50,
    48, 99, 50, 53, 54, 102, 50, 54, 50, 49, 52, 52, 100, 52, 48, 57, 54, 97, 56, 98, 51, 50, 98, 54, 52, 99, 50, 53, 54, 98, 54,
    52, 100, 56, 49, 57, 50, 99, 50, 53, 54, 102, 49, 48, 48, 48, 48, 48, 98, 54, 52,
];
const USAGE: &[u8] = &[
    152, 37, 98, 51, 49, 98, 51, 50, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97,
    48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48,
    97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48, 97, 48,
];
const PRICE: &[u8] = &[
    132, 130, 98, 49, 55, 97, 51, 99, 85, 83, 68, 100, 98, 117, 114, 110, 101, 116, 101, 114, 109, 115,
];
const EVENT: &[u8] = &[131, 130, 98, 49, 57, 97, 55, 99, 69, 85, 82, 99, 102, 101, 101];
