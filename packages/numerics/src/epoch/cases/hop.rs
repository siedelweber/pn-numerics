//! Limits between the closed ledger and the closing finding of Allocation (´dec:pnfirst:hop´).
use super::*;
use crate::epoch::reason::Reason;

/// The answer of Check at one limit in work: its findings, what it spent, and the debit that did not fit any more.
type Stop = (Vec<Finding>, u64, u64);

fn stop(c: &Causes, r: &Record, work: u64) -> Stop {
    let limits = Limits { work, ..AMPLE };
    let reply = check::run(c, r, limits);
    verdict::receipt(c, &reply.receipt, Operation::Check);
    let j = &reply.result;
    let Conclusion::NotEstablished { fault: f } = &j.conclusion else {
        panic!("{work}: expected limit, found {j:?}")
    };
    limits::exhausted(f, &reply.receipt, Category::Work, limits);
    let FaultKind::ResourceExhausted(event) = f.kind else {
        unreachable!()
    };
    let (spent, debit) = (f.spent.work, event.requested);
    if f.origin == Origin::Limit {
        assert_eq!((f.place.field, f.place.row), ("account", None), "{work}");
    }
    assert_eq!(f.phase, super::super::account::Phase::Verification);
    assert_eq!(f.witness, None);
    assert_eq!(j.reached, Part::Allocation);
    assert_eq!(j.findings.last().expect("unresolved allocation").place, f.place);
    (reply.result.findings, spent, debit)
}

// More work never establishes less, so halving finds the first limit that establishes this many findings.
fn first(c: &Causes, r: &Record, top: u64, count: usize) -> u64 {
    let (mut low, mut high) = (0, top);
    while low < high {
        let work = low + (high - low) / 2;
        let findings = check::run(c, r, Limits { work, ..AMPLE }).result.findings;
        let established = findings.iter().take_while(|f| f.state == FindingState::Established).count();
        if established < count {
            low = work + 1;
        } else {
            high = work;
        }
    }
    low
}

#[derive(Default)]
struct Seen {
    established: usize,
    /// A stop in the work for A or for B directly after the ledger, and whether it showed their comparison.
    people: [bool; 2],
    comparisons: [bool; 2],
    shared: bool,
}

impl Seen {
    /// The ledger closes with five findings. A and B follow, and then the closing one.
    fn observe(&mut self, found: &[Finding], expected: &[Finding], work: u64) {
        let (last, prior) = found.split_last().expect("unresolved allocation");
        assert!(prior.len() >= self.established, "lost a finding at {work}");
        self.established = prior.len();
        assert_eq!(prior, &expected[..prior.len()], "ledger or allocation at {work}");
        assert_eq!((last.part, last.state), (Part::Allocation, FindingState::Unresolved));
        assert_eq!(
            (last.reason.map(Reason::code), &last.detail),
            (Some("limit"), &None),
            "{work}"
        );
        let lent = last.place.field == "Epoch.width";
        // Factor formation follows the ledger and precedes personal allocation (´conv:pnset:cost´).
        if matches!(
            last.place.field,
            "standing_rules.masses[Opinion]" | "standing_rules.masses[Registration]"
        ) {
            assert_eq!(prior.len(), 5);
            assert_eq!(last.place.projection, Projection::Causes);
            assert_eq!(last.place.row, None);
            assert_eq!(last.subject, None);
            assert_eq!(last.evidence, []);
            return;
        }
        match (prior.len(), &last.subject) {
            (5 | 7, None) => {
                assert_eq!(last.evidence, [], "evidence of nobody at {work}");
                assert!(lent || last.place.field == "account", "{work} {:?}", last.place);
                assert_eq!((last.place.projection, last.place.row), (Projection::Epoch, None));
                self.shared |= prior.len() == 5;
            }
            (5 | 6, Some(_)) => {
                // Work is lent at that place only in the hop and for the closing finding (´dec:pnfirst:hop´).
                assert!(!lent, "a person in the hop at {work}: {last:?}");
                let i = expected[5..7].iter().position(|f| f.subject == last.subject).expect("A or B");
                assert!(prior.len() == 5 || i == 1, "repeated allocation at {work}");
                self.people[i] |= prior.len() == 5;
                if self.comparisons[i] || !last.evidence.is_empty() {
                    assert_eq!(last.evidence, expected[5 + i].evidence, "comparison at {work}");
                    self.comparisons[i] = true;
                }
            }
            _ => panic!("forbidden Allocation prefix at {work}: {found:?}"),
        }
    }
}

fn walk(id: &str) {
    let (c, r) = inputs::input(id);
    let ample = check::run(&c, &r, AMPLE);
    registrations::replay_one(registrations::named(id), &c, &ample);
    let expected = &ample.result.findings;
    let top = ample.receipt.usage.work;
    let (low, high) = (first(&c, &r, top, 5), first(&c, &r, top, 8));
    assert!(0 < low && low < high, "{id} {low}..{high}");
    let mut seen = Seen::default();
    let mut work = low;
    while work < high {
        let answer = stop(&c, &r, work);
        seen.observe(&answer.0, expected, work);
        // Up to `last` the refused debit still does not fit. If the answer and the spend are the same there, Check
        // stopped at the same step, and so it did for every limit between the two. Otherwise the next limit runs.
        let last = (answer.1 + answer.2).min(high) - 1;
        let same = last > work && stop(&c, &r, last) == answer;
        work = if same { last + 1 } else { work + 1 };
    }
    assert!(
        seen.shared && seen.people == [true; 2],
        "missing a stop of {id} in {low}..{high}"
    );
}

/// Claim: A limit in the hop names nobody, and a limit in the work for one person names this person.
/// Evidence: Judge Check by its own findings at every limit at which its answer can change, without a cell that goes to
/// another person in R and with one in Q1 (´dec:pnfirst:hop´).
/// ´test:unit:hop-limits´
#[test]
fn hop_limits() {
    let mut runs = Runs::default();
    for (name, id) in [("L14 Check", "R"), ("Q32 Check", "Q1")] {
        runs.row(name, || walk(id));
    }
    runs.finish();
}
