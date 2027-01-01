//! Enclosures on b significant binary digits. The scores and the hop of the trial round with them after every completed
//! operation (´alg:pnwidth:round´). Each end stands on the grid of its own scale (´def:pnwidth:digits´). A long division
//! proposes the scale and the neighbours, and exact calls alone prove them (´alg:pnwidth:digits´).

use crate::epoch::reason::Reason;
use std::borrow::Cow;
use std::cmp::Ordering::{Equal, Greater, Less};

use super::super::values::{Origin, Pair};
use super::producer::{self, Number, order};
use super::{Account, Epoch, Fault, FaultKind, Place, place};

const AT: Place = place(Epoch, "Epoch.trial");

/// The lower and the upper end. No scale is kept, because a new proposal costs next to nothing beside its proof.
pub(in crate::epoch) struct Digits(Number, Number);

impl Digits {
    /// Every divisor of a pass is positive by construction, so another one is a mistake of the route
    /// (´arg:pnwidth:divisors´).
    pub(super) fn positive(&self, a: &mut Account) -> Result<(), Fault> {
        if a.equal(self.0.text().as_bytes(), b"0")? {
            return Err(identity(a));
        }
        Ok(())
    }

    pub(super) fn copy(&self, a: &mut Account) -> Result<Self, Fault> {
        Ok(Self(Number::paid(self.0.text(), a)?, Number::paid(self.1.text(), a)?))
    }

    pub(in crate::epoch) fn into_pair(self) -> Pair {
        Pair {
            lower: self.0.into_fraction(),
            upper: self.1.into_fraction(),
        }
    }
}

pub(super) fn identity(a: &Account) -> Fault {
    a.fault(FaultKind::BackendFailure, AT, Reason::IDENTITY)
}

/// Powers of two by exponent for one pass. A full table still answers and keeps nothing new (´conv:pnwidth:digits´).
pub(in crate::epoch) struct Powers {
    capacity: usize,
    entries: Vec<(i32, Number)>,
}

impl Powers {
    pub(in crate::epoch) fn new(capacity: usize) -> Self {
        Self {
            capacity,
            entries: Vec::new(),
        }
    }

    fn get(&mut self, a: &mut Account, k: i32) -> Result<Cow<'_, Number>, Fault> {
        a.visit()?;
        let mut at = 0;
        while let Some((key, _)) = self.entries.get(at) {
            a.visit()?;
            if *key == k {
                return Ok(Cow::Borrowed(&self.entries[at].1));
            }
            at += 1;
        }
        let value = power_of_two(a, k)?;
        if at >= self.capacity {
            return Ok(Cow::Owned(value));
        }
        a.row::<(i32, Number)>()?;
        // `push` alone would request several rows at once, and only one is paid (´dec:pnfirst:charges´).
        self.entries.reserve_exact(1);
        self.entries.push((k, value));
        Ok(Cow::Borrowed(&self.entries[at].1))
    }
}

// Doubling digits by hand would save loans on a miss, but then every grid would rest on that loop without a proof.
pub(super) fn power_of_two(a: &mut Account, k: i32) -> Result<Number, Fault> {
    let mut value = Number::paid("1", a)?;
    let mut factor = Number::paid(if k < 0 { "1/2" } else { "2" }, a)?;
    let mut rest = k.unsigned_abs();
    while rest > 0 {
        a.visit()?;
        if rest % 2 == 1 {
            value = producer::product(AT, &value, &factor, a)?;
        }
        rest /= 2;
        if rest > 0 {
            factor = producer::product(AT, &factor, &factor, a)?;
        }
    }
    Ok(value)
}

/// Eighteen decimal digits to a limb and the most significant limb first, so that slices of one length compare as their
/// numbers do. So many limbs hold four times a component of 4,096 bits.
const LIMBS: usize = 69;
const LIMB: u64 = 10_u64.pow(18);

// A sign is no digit. It spoils only the proposal, and the proof then refuses a negative end.
fn limbs(text: &str) -> [u64; LIMBS] {
    let mut limbs = [0; LIMBS];
    for (limb, digits) in limbs.iter_mut().rev().zip(text.as_bytes().rchunks(18)) {
        *limb = digits.iter().fold(0, |n, digit| 10 * n + u64::from(digit & 15));
    }
    limbs
}

fn twice(n: &mut [u64], mut carry: u64) {
    for limb in n.iter_mut().rev() {
        let doubled = 2 * *limb + carry;
        *limb = doubled % LIMB;
        carry = doubled / LIMB;
    }
}

fn subtract(n: &mut [u64], other: &[u64]) {
    let mut borrow = 0;
    for (limb, part) in n.iter_mut().zip(other).rev() {
        let left = *limb + LIMB - part - borrow;
        *limb = left % LIMB;
        borrow = u64::from(left < LIMB);
    }
}

// The index as a number for the proof.
fn propose(a: &mut Account, x: &Number, bits: i32) -> Result<(i32, Number), Fault> {
    let (k, index) = leading(a, x, bits)?;
    a.text(3 * 18)?;
    let [high, middle, low] = index;
    let digits = format!("{high:018}{middle:018}{low:018}");
    Ok((k, Number::paid(digits.trim_start_matches('0'), a)?))
}

/// Divide a positive x into its first binary digits. The place of the first one is k, and all together are the index. A
/// step makes at most four passes over the limbs, each paid like a comparison (´tab:pnfirst:charges´). Nothing here exceeds
/// four times a component of x, so one digit more than its text has is room enough. The search takes the digits as they are,
/// without a proof (´alg:pnwidth:convert´).
pub(super) fn leading(a: &mut Account, x: &Number, bits: i32) -> Result<(i32, [u64; 3]), Fault> {
    let text = x.text();
    a.order(1, text.len())?;
    let (top, bottom) = text.split_once('/').unwrap_or((text, "1"));
    let from = LIMBS.saturating_sub(text.len() / 18 + 1);
    let (mut numerator, mut denominator) = (limbs(top), limbs(bottom));
    let (rest, divisor) = (&mut numerator[from..], &mut denominator[from..]);
    let passes = 4 * size_of_val(rest);
    let mut k = -1;
    while rest >= divisor {
        a.visit()?;
        a.order(1, passes)?;
        twice(divisor, 0);
        k += 1;
    }
    let mut index = [0; 3];
    let mut missing = bits;
    while missing > 0 {
        a.visit()?;
        a.order(1, passes)?;
        twice(rest, 0);
        let one = rest >= divisor;
        if one {
            subtract(rest, divisor);
        }
        twice(&mut index, u64::from(one));
        if one || missing < bits {
            missing -= 1;
        } else {
            k -= 1;
        }
    }
    Ok((k, index))
}

// Canonical integers compare by length and then by digits.
fn magnitude(n: &Number) -> (usize, &str) {
    (n.text().len(), n.text())
}

// With 2ᵇ⁻¹ ≤ index < 2ᵇ both neighbours lie from 2ᵏ to 2ᵏ⁺¹. Then x between them proves the scale too, without a loan for
// either power (´alg:pnwidth:digits´). Measuring x in steps would shorten the comparisons, but an x with a long odd
// denominator would outgrow the limit there on the way to an end that fits.
fn prove(
    a: &mut Account,
    p: &mut Powers,
    bits: i32,
    x: &Number,
    (k, index): (i32, &Number),
    upper: bool,
) -> Result<Number, Fault> {
    for (exponent, below) in [(bits - 1, false), (bits, true)] {
        let bound = p.get(a, exponent)?;
        a.order(1, bound.text().len().max(index.text().len()))?;
        if (magnitude(index) < magnitude(&bound)) != below {
            return Err(identity(a));
        }
    }
    let step = p.get(a, k + 1 - bits)?;
    let low = producer::product(AT, index, &step, a)?;
    a.visit()?;
    match order(AT, x, &low, a)? {
        Less => return Err(identity(a)),
        Equal => return Ok(low),
        Greater => {}
    }
    let high = producer::sum(AT, &low, &step, a)?;
    a.visit()?;
    if order(AT, x, &high, a)? != Less {
        return Err(identity(a));
    }
    Ok(if upper { high } else { low })
}

fn round(a: &mut Account, p: &mut Powers, bits: i32, x: &Number, upper: bool) -> Result<Number, Fault> {
    if a.equal(x.text().as_bytes(), b"0")? {
        return Number::paid("0", a);
    }
    let (k, index) = propose(a, x, bits)?;
    if k >= bits - 4096 {
        return prove(a, p, bits, x, (k, &index), upper);
    }
    // The step can be no number here, but at 2ᵇ times x it is one, and the end found there comes back exactly. So only an
    // end that is no number itself is refused, and every x below the least power (´alg:pnwidth:digits´).
    a.visit()?;
    let least = p.get(a, -4095)?;
    if order(AT, x, &least, a)? == Less {
        return Err(Fault {
            origin: Origin::Backend,
            ..a.fault(FaultKind::Unsupported, AT, Reason::SIZE)
        });
    }
    let scale = p.get(a, bits)?;
    let larger = producer::product(AT, x, &scale, a)?;
    let end = round(a, p, bits, &larger, upper)?;
    let scale = p.get(a, bits)?;
    producer::quotient(AT, &end, &scale, a)
}

pub(in crate::epoch) fn enclose(
    a: &mut Account,
    p: &mut Powers,
    bits: u32,
    (low, high): (&Number, &Number),
) -> Result<Digits, Fault> {
    let bits = bits.cast_signed();
    let ends = Digits(round(a, p, bits, low, false)?, round(a, p, bits, high, true)?);
    if order(AT, &ends.0, &ends.1, a)? == Greater {
        return Err(identity(a));
    }
    Ok(ends)
}

pub(in crate::epoch) fn sum(a: &mut Account, p: &mut Powers, bits: u32, terms: &[&Digits]) -> Result<Digits, Fault> {
    let mut side = |end: fn(&Digits) -> &Number| {
        let mut total = Number::paid("0", a)?;
        for term in terms {
            a.visit()?;
            total = producer::sum(AT, &total, end(term), a)?;
        }
        Ok::<_, Fault>(total)
    };
    let (low, high) = (side(|x| &x.0)?, side(|x| &x.1)?);
    enclose(a, p, bits, (&low, &high))
}

pub(in crate::epoch) fn product(a: &mut Account, p: &mut Powers, bits: u32, x: &Digits, y: &Digits) -> Result<Digits, Fault> {
    let low = producer::product(AT, &x.0, &y.0, a)?;
    let high = producer::product(AT, &x.1, &y.1, a)?;
    enclose(a, p, bits, (&low, &high))
}

pub(in crate::epoch) fn quotient(
    a: &mut Account,
    p: &mut Powers,
    bits: u32,
    dividend: &Digits,
    divisor: &Digits,
) -> Result<Digits, Fault> {
    let low = producer::quotient(AT, &dividend.0, &divisor.1, a)?;
    let high = producer::quotient(AT, &dividend.1, &divisor.0, a)?;
    enclose(a, p, bits, (&low, &high))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::account::Limits;
    use crate::epoch::fixtures::{multiple, power};
    use crate::epoch::values::Operation;

    fn account() -> Account {
        let limits = Limits {
            storage: 1 << 20,
            work: 1 << 40,
            ..Limits::default()
        };
        Account::new(Operation::Evaluate, limits)
    }

    /// Storage, the work outside the loans and the work of nrz.
    fn spent(a: Account) -> (u64, u64, u64) {
        let receipt = a.reply(()).receipt;
        (
            receipt.usage.storage,
            receipt.usage.work - receipt.child_work,
            receipt.child_work,
        )
    }

    /// Claim: A power is paid once, a hit costs neither storage nor a loan, and a full table still answers.
    /// Evidence: Counted by hand with room for one power. For 1/8 the texts 1, 1/2, 1/2, 1/4 and 1/8 take 13 bytes beside
    /// the row, and the work is the lookup, two binary digits of the exponent and the row. For 8 five bytes suffice, and the
    /// work is the lookup, one key and two digits. The hit pays for the lookup and one key. A second copy, a free row, an
    /// evicted power or one kept past the capacity changes a sum. The list has room only for the row that was paid.
    /// (´verif:pnwidth:digit-limits´) (´tab:pnfirst:charges´) ´claim:pnwidth:evaluate-power-hit´
    /// ´test:unit:full-table-keeps-first-power´
    #[test]
    fn full_table_keeps_first_power() {
        let row = u64::try_from(size_of::<(i32, Number)>()).unwrap();
        let mut p = Powers::new(1);
        for (k, text, storage, work) in [(-3, "1/8", 13 + row, 4), (3, "8", 5, 4), (-3, "1/8", 0, 2)] {
            let mut a = account();
            assert_eq!(p.get(&mut a, k).unwrap().text(), text);
            let (kept, own, lent) = spent(a);
            assert_eq!((kept, own, lent > 0), (storage, work, storage > 0), "{text}");
        }
        assert_eq!(p.entries.capacity(), 1);
    }

    /// Claim: No wrong proposal becomes an end.
    /// Evidence: One third lies in [1/4,1/2), where a step of four digits is 1/32. The index 10 gives its neighbours 5/16 and
    /// 11/32. In steps of 1/16 the index 5 has three digits and gives 5/16 and 3/8, which contain 1/3 but are not adjacent.
    /// In steps of 1/64 the index 21 has five and gives an end that is too fine. Only the range of the index shows these two.
    /// The indices 9 and 11 are one step off, and each fails at one comparison. So does 9 for 5/16, which is then the upper
    /// neighbour itself. The last order alone refuses [1,0].
    /// (´verif:pnwidth:digit-limits´) ´claim:pnwidth:evaluate-adjacency´
    /// ´test:unit:wrong-proposals-fail´
    #[test]
    fn wrong_proposals_fail() {
        let mut a = account();
        let mut p = Powers::new(4);
        let [third, contact, one, zero] = ["1/3", "5/16", "1", "0"].map(|text| Number::paid(text, &mut a).unwrap());
        let mut ends = |x, k, digits| {
            let index = Number::paid(digits, &mut a).unwrap();
            [false, true].map(|upper| match prove(&mut a, &mut p, 4, x, (k, &index), upper) {
                Ok(end) => end.text().to_owned(),
                Err(fault) => format!("{:?} {}", fault.kind, fault.predicate.code()),
            })
        };
        assert_eq!(ends(&third, -2, "10"), ["5/16", "11/32"]);
        for (x, k, digits) in [
            (&third, -1, "5"),
            (&third, -3, "21"),
            (&third, -2, "9"),
            (&third, -2, "11"),
            (&contact, -2, "9"),
        ] {
            assert_eq!(ends(x, k, digits), ["BackendFailure identity"; 2], "{digits}");
        }
        let reversed = enclose(&mut a, &mut p, 4, (&one, &zero)).err().unwrap();
        assert_eq!(reversed, a.fault(FaultKind::BackendFailure, AT, Reason::IDENTITY));
    }

    /// Claim: With its powers at hand an enclosure pays once for every text, lookup and probe.
    /// Evidence: Counted by hand for the point 1/3 on four digits, twice the same for its two ends. The texts are 54 digits of
    /// scratch, the index 10, 5/16 and 11/32, together 65 bytes. The work is the test for zero, the reading, five binary digits
    /// at a visit and a block each, lookups of 2, 3 and 4 for the three powers, two comparisons of the index and two probes,
    /// together 25. A probe, lookup or discarded text that is free or paid twice changes a sum, although both ends stay right.
    /// (´conv:pnwidth:digits´) (´tab:pnfirst:charges´) ´claim:pnwidth:evaluate-digit-payments´
    /// ´test:unit:enclosure-payments´
    #[test]
    fn enclosure_payments() {
        let third = Number::paid("1/3", &mut account()).unwrap();
        let mut p = Powers::new(3);
        enclose(&mut account(), &mut p, 4, (&third, &third)).unwrap();
        let mut a = account();
        enclose(&mut a, &mut p, 4, (&third, &third)).unwrap();
        let (kept, own, _) = spent(a);
        assert_eq!((kept, own), (2 * 65, 2 * 25));
    }

    /// Claim: At either end of the range a pair that fits is found, and an end below the least power is refused.
    /// Evidence: 1/(2⁴⁰⁹⁵−1) lies just above the least power, and its other neighbour is no number. 2⁴⁰⁹⁵+1 lies just above the
    /// greatest power, and its upper neighbour on four digits is 9·2⁴⁰⁹². A way that forms the other neighbour or the next
    /// power stops with `size`. Below the least power zero as the lower end leaves the refusal to the upper one, which a
    /// clamped scale would round to 2⁻⁴⁰⁹⁵. No case can ask for the first two, since the routes may differ there.
    /// (´alg:pnwidth:digits´) (´verif:pnwidth:digit-limits´) ´claim:pnwidth:evaluate-digit-range´
    /// ´test:unit:ends-of-the-range´
    #[test]
    fn ends_of_the_range() {
        let mut a = account();
        let mut p = Powers::new(8);
        let greatest = power(4095);
        // 2⁴⁰⁹⁵ ends in 8.
        let beside = |last: char| format!("{}{last}", &greatest[..greatest.len() - 1]);
        let mut number = |text: &str| Number::paid(text, &mut a).unwrap();
        let above = number(&format!("1/{}", beside('7')));
        let below = number(&format!("1/{}", beside('9')));
        let large = number(&beside('9'));
        let (one, zero) = (number("1"), number("0"));
        let least = enclose(&mut a, &mut p, 4, (&above, &one)).unwrap().into_pair();
        assert_eq!(least.lower.0, format!("1/{greatest}"));
        let most = enclose(&mut a, &mut p, 4, (&one, &large)).unwrap().into_pair();
        assert_eq!(most.upper.0, multiple(9, 4092));
        let refused = enclose(&mut a, &mut p, 4, (&zero, &below)).err().unwrap();
        assert_eq!(
            (refused.kind, refused.origin, refused.predicate),
            (FaultKind::Unsupported, Origin::Backend, Reason::SIZE)
        );
    }
}
