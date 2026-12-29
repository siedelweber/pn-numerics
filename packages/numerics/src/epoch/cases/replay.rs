//! Ordered independent replay (´tab:pnfirst:findings´).
use super::*;
use Part::*;
use assessment::{assessment, point, q, schedule, test};
use inputs::{actor, t};

fn place(field: &'static str, row: Option<u32>) -> Place {
    let projection = if field.starts_with("Record.") {
        Projection::Record
    } else if field.starts_with("Epoch.") {
        Projection::Epoch
    } else {
        Projection::Causes
    };
    Place { projection, field, row }
}

fn closed(part: Part, field: &'static str, detail: Option<Detail>, evidence: Vec<Comparison>) -> Finding {
    Finding {
        part,
        place: place(field, None),
        subject: None,
        state: FindingState::Established,
        reason: None,
        evidence,
        detail,
    }
}

pub(super) fn opening() -> Vec<Finding> {
    vec![
        closed(Association, "Record.causes", None, vec![]),
        closed(Declarations, "Present.price", None, vec![]),
    ]
}

fn offset(id: &str, a: &Key) -> u32 {
    let order = match id {
        "S13" => &["A", "B", "C", "D", "E"][..],
        "V2" => &["B"][..],
        "Q3" => &["D", "C", "B", "A"][..],
        "V12" | "Q14" | "Q16" | "Q33" | "Q39" => &["C", "B", "A"][..],
        "W12" | "Q15" | "Q17" | "Q38" | "ThreeHulls" => &["B", "C", "A"][..],
        "W1" | "V19" | "W9" | "W10" | "W11" => &["C", "A", "B"][..],
        "Q18" => &["B", "A", "C"][..],
        "V13" | "V17" | "J17" | "S16" | "S17" | "H11" | "H-P16" | "Q2" | "Q4" | "Q7" | "Q8" | "Q23" | "Q31" | "Q34"
        | "BigFull" => &["B", "A"][..],
        "W6" => &["B", "AB"][..],
        _ => &["A", "B", "C"][..],
    };
    u32::try_from(order.iter().position(|k| actor(k) == *a).unwrap()).unwrap()
}
fn person(id: &str, part: Part, a: &Key, detail: Detail, evidence: Vec<Comparison>) -> Finding {
    let mut f = closed(part, "Entering.F", Some(detail), evidence);
    f.place.row = Some(offset(id, a));
    f.subject = Some(a.clone());
    f
}
fn accounts(id: &str, a: &Assessment, findings: &mut Vec<Finding>) {
    for (author, proof) in a.ledger.authors.iter().zip(&a.solvency) {
        let acts = a
            .ledger
            .acts
            .iter()
            .filter(|x| x.author == author.actor)
            .map(|x| x.act.clone())
            .collect();
        let d = Detail::Ledger {
            account: Box::new(author.clone()),
            acts,
        };
        findings.push(person(id, Ledger, &author.actor, d, vec![proof.comparison.clone()]));
    }
    findings.push(closed(
        Ledger,
        "Epoch.Ledger",
        Some(Detail::Totals(Box::new(a.ledger.total.clone()))),
        vec![],
    ));
}

/// The balance of a person against the price of their acts, which only decides the emission.
pub(super) fn emission(id: &str, p: &amounts::Person, pass: bool) -> Comparison {
    let unit = assessment::unit(id);
    let [_, _, debit, balance] = p.books;
    test(
        Some(actor(p.who)),
        assessment::amount(&unit, balance),
        Relation::GreaterEqual,
        assessment::amount(&unit, debit),
        pass,
    )
}

fn allocation(id: &str, sol: &Solution, findings: &mut Vec<Finding>) {
    let data = amounts::numbers(id);
    for ((source, hull), p) in sol.sources.iter().zip(&sol.hulls).zip(&data.people) {
        let cells = sol.cells.iter().filter(|x| x.author == source.actor).cloned().collect();
        let d = Detail::Allocation(cells, Box::new(source.clone()), Box::new(hull.clone()));
        // The emission is full where the balance reaches pH, and nowhere else.
        let proof = emission(id, p, p.standing[2] == "1");
        findings.push(person(id, Allocation, &source.actor, d, vec![proof]));
    }
    let width = Detail::Width(sol.width.clone());
    findings.push(closed(Allocation, "Epoch.width", Some(width), vec![]));
    findings.push(attempt(id));
}

/// The supplied support around the range that Check finds itself. The support alone chooses the rung, not the range
/// inside it (´alg:pnwidth:verdict´).
pub(super) fn attempt(id: &str) -> Finding {
    let [lower, upper] = write::support(id);
    let found = write::fresh(id, Operation::Check).unwrap_or_else(|| point("0"));
    let compare = |left, right, verdict| {
        Comparison::Tested(Tested {
            subject: None,
            left,
            relation: Relation::LessEqual,
            right,
            verdict,
        })
    };
    let except = |row: &str| if id == row { Verdict::Fail } else { Verdict::Pass };
    let (fence, rung) = match upper {
        "0" | "1" => (Verdict::Pass, "1"),
        "8" => (Verdict::Fail, "0"),
        _ => (Verdict::Indecisive, "0"),
    };
    let evidence = vec![
        compare(point(lower), found.clone(), except("X24")),
        compare(found, point(upper), except("Q10-Zero")),
        compare(write::range(lower, upper), point("1"), fence),
    ];
    let mut attempt = closed(Attempts, "Record.attempts.support", Some(Detail::Selected(q(rung))), evidence);
    attempt.place.row = Some(0);
    attempt
}

fn equilibrium(id: &str, sol: &Solution, findings: &mut Vec<Finding>) {
    for row in &sol.standing {
        findings.push(person(id, Equilibrium, &row.actor, Detail::Equilibrium(row.clone()), vec![]));
    }
}

fn personal_gates(id: &str, a: &Assessment, b: &Admission, findings: &mut Vec<Finding>) {
    findings.push(closed(Capacity, "Present.K", None, vec![a.capacity.clone()]));
    findings.push(closed(Policy, "Present.d", None, vec![a.policy.clone()]));
    let certificate = if id == "V29" {
        test(None, q("1"), Relation::LessEqual, q("1"), true)
    } else {
        b.certificate.clone()
    };
    findings.push(closed(Certificate, "Epoch.certificate", None, vec![certificate]));
    for safe in &b.safety {
        let stamps = b.stamps.iter().filter(|x| x.author == safe.actor).cloned().collect();
        findings.push(person(
            id,
            Safety,
            &safe.actor,
            Detail::Safety(stamps),
            vec![safe.comparison.clone()],
        ));
    }
}
fn gates(id: &str, a: &Assessment, b: &Admission, findings: &mut Vec<Finding>) {
    personal_gates(id, a, b, findings);
    let d = amounts::numbers(id);
    let door = test(None, q(d.door[0]), Relation::GreaterEqual, q(d.door[3]), d.door_holds());
    findings.push(closed(Door, "Epoch.door", None, vec![door]));
    findings.push(closed(Delivery, "Epoch.Schedule", None, vec![]));
}

pub(super) fn barrier() -> Barrier {
    Barrier {
        predicate: "next policy",
        evidence: test(
            None,
            base::value(Quantity::Ratio, "3/37", &inputs::s(), &t()),
            Relation::LessEqual,
            ratio("1/20", &inputs::s()),
            false,
        ),
    }
}

/// Ends the findings at the gate that the row names. There it repeats the failed comparison, which the numbers must give.
fn finish(id: &str, mut j: Judgment) -> Judgment {
    let row = registrations::named(id);
    if !row.fails() {
        return j;
    }
    let (part, subject) = (row.part(), row.subject());
    let i = j
        .findings
        .iter()
        .position(|f| f.part == part && f.subject == subject)
        .unwrap();
    j.findings.truncate(i + 1);
    let last = &mut j.findings[i];
    last.reason = Some(row.word);
    last.state = FindingState::Contradicted;
    last.detail = None;
    j.reached = part;
    j.conclusion = Conclusion::Invalid;
    // A person who cannot pay stays at their own row of F.
    if part != Ledger {
        last.place = place(row.field, None);
    }
    row.accepts(last.place);
    if part == Delivery {
        j.conclusion = Conclusion::Undelivered(barrier());
    } else {
        assert_eq!(last.evidence, [outward::comparison(row)], "{id}");
    }
    j
}

pub(super) fn recovered(id: &str) -> Judgment {
    let a = assessment(id);
    let mut findings = opening();
    accounts(id, &a, &mut findings);
    let mut conclusion = Conclusion::Invalid;
    if let AfterSolvency::Judged(b) = &a.after {
        allocation(id, &b.solution, &mut findings);
        equilibrium(id, &b.solution, &mut findings);
        gates(id, &a, b, &mut findings);
        conclusion = Conclusion::Valid(Box::new(a.ledger), b.solution.standing.clone(), Box::new(schedule(id)));
    }
    finish(
        id,
        Judgment {
            reached: Delivery,
            findings,
            conclusion,
        },
    )
}

pub(super) fn books(id: &str) -> Vec<Finding> {
    let a = assessment(id);
    let mut findings = opening();
    accounts(id, &a, &mut findings);
    findings
}

/// S15 stops after the attempt. A door stop also keeps the standing and personal gates.
pub(super) fn before_stop(id: &str) -> Vec<Finding> {
    let a = assessment(id);
    let AfterSolvency::Judged(b) = &a.after else {
        panic!("{id} does not reach allocation")
    };
    let mut findings = books(id);
    allocation(id, &b.solution, &mut findings);
    if id != "S15" {
        equilibrium(id, &b.solution, &mut findings);
        personal_gates(id, &a, b, &mut findings);
    }
    findings
}
