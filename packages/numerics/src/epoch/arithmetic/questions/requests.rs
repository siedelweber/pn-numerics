//! Inspect each question inside its own store (´alg:pnfirst:admission´).
use super::*;
use nrz_cas::{
    Handle,
    Reference::{self, Local},
    domain::{AmbientDomain, ContextDraft, HeaderDraft, RegionDraft, RegionExpr},
    syntax::{AtomicSort, Branch, Declaration, Draft, Environment, ExpressionDraft, Field, Operator, Sort},
};

pub(super) fn policies() -> [RefinementPolicy; 3] {
    [16, 32, 64].map(|precision| RefinementPolicy {
        version: 1,
        precision,
        rounds: 1,
        grid_ceiling: 4096,
        term_ceiling: 4096,
        reduction_ceiling: 4,
        checking_work: 0,
    })
}

fn real() -> Sort {
    Sort::Value(AtomicSort::Scalar(Field::Real))
}

pub(super) fn expression(operator: Operator, header: Reference, operands: Vec<Reference>) -> Draft {
    Draft::Expression(ExpressionDraft {
        operator,
        sort: real(),
        space: None,
        header,
        scope: vec![],
        binding: None,
        operands,
    })
}

/// A region under this header and a context on it without assumptions. The region is admitted at this slot.
pub(super) fn context(header: &Reference, slot: u32, region: RegionExpr) -> [Draft; 2] {
    [
        Draft::Region(RegionDraft {
            header: header.clone(),
            scope: vec![],
            ambient: AmbientDomain::Assignments,
            expression: region,
        }),
        Draft::Context(ContextDraft::Root {
            header: header.clone(),
            admissible: Local(slot),
            assumptions: vec![],
        }),
    ]
}

fn term(operator: Operator, children: &[u32]) -> Draft {
    expression(operator, Local(0), children.iter().copied().map(Local).collect())
}

fn literal(s: &str, b: &mut Budget) -> Draft {
    term(Operator::Rational(rational(s, b)), &[])
}

// Numbers here are store slots. The three leading slots are header, full domain and root context.
fn fixed(name: &str, b: &mut Budget) -> Vec<Draft> {
    use Operator::*;
    let mut env = Environment::default();
    let mut terms = Vec::new();
    if matches!(name, "AskBox" | "AskOffset") {
        for key in ["x0", "x1"] {
            env.declarations.push(Declaration {
                key: key.into(),
                display_name: key.into(),
                sort: real(),
            });
            terms.push(term(Free(key.into()), &[]));
        }
    }
    match name {
        "AskBox" => terms.push(term(Sub, &[3, 4])),
        "AskChain" => terms.extend([literal("8", b), literal("2", b), term(Sub, &[3, 4]), term(Div, &[5, 4])]),
        "AskPower" => terms.extend([
            literal("9", b),
            literal("1/2", b),
            term(GeneralPower(Branch::StrictReal), &[3, 4]),
            literal("2", b),
            term(PositivePower, &[5, 6]),
        ]),
        "AskOffset" => terms.extend([literal("8", b), term(Sub, &[4, 5])]),
        "AskLinks" => terms.extend([
            literal("9", b),
            literal("4", b),
            literal("5", b),
            term(Neg, &[4]),
            term(NaturalLog, &[4]),
            term(Exponential, &[4]),
            term(Sigmoid, &[4]),
            term(Tanh, &[4]),
            literal("1/2", b),
            term(GeneralPower(Branch::StrictReal), &[4, 11]),
            literal("3/2", b),
            term(PositivePower, &[4, 13]),
        ]),
        _ => panic!("no request fixture for {name}"),
    }
    let mut drafts = vec![Draft::Header(HeaderDraft::Core(env))];
    drafts.extend(context(&Local(0), 1, RegionExpr::Ambient));
    drafts.extend(terms);
    drafts
}

pub(super) fn inspect(row: &Row, cas: &mut Cas, request: &EnclosureRequest, plan: &[RefinementPolicy; 3], loan: &Budget) {
    // A budget of its own pays for this. nrz gives a vertex that is already there its old number, so
    // admitting the fixed graph again shows a wrong operator, operand or order as another number than in
    // a fresh store, and a vertex too few or too many in the count.
    let b = &mut reader();
    let drafts = fixed(row.name, b);
    let count = cas.counts().vertices;
    let handles = cas.admit(&drafts, b).unwrap();
    let mut fresh = Cas::new(Limits::default()).unwrap();
    let ordered = fresh.admit(&drafts, b).unwrap();
    let numbers = |list: &[Handle]| list.iter().map(Handle::logical_id).collect::<Vec<_>>();
    assert_eq!(numbers(&handles), numbers(&ordered), "operator, operands or order");
    assert_eq!(count, fresh.counts().vertices, "missing or extra vertices");
    let pairs: &[[&str; 2]] = if matches!(row.name, "AskBox" | "AskOffset") {
        &[["1", "2"], ["5", "7"]]
    } else {
        &[]
    };
    let expected = EnclosureRequest {
        target: handles.last().unwrap().clone(),
        context: handles[2].clone(),
        coordinates: pairs
            .iter()
            .zip(&handles[3..])
            .map(|([lower, upper], variable)| CoordinateBound {
                coordinate: variable.clone(),
                interval: Interval::new(rational(lower, b), rational(upper, b), b).unwrap(),
            })
            .collect(),
        goal: if row.name == "AskBox" {
            EnclosureGoal::LessThan(Rational::zero())
        } else {
            EnclosureGoal::Width
        },
    };
    assert_eq!(request, &expected);
    assert_eq!(plan, &policies());
    let work = AMPLE - row.visits;
    assert_eq!(
        loan.limits(),
        &Limits {
            work,
            arithmetic_steps: work,
            integer_exponent: 4096,
            component_bits: 4096,
            intermediate_bits: 8192,
            literal_bytes: 2470,
            output_bytes: 16_777_216,
            ..Limits::default()
        }
    );
}
