//! The scores and the hop of Check's trial carry these ends (´alg:pnwidth:round´).
//!
//! Scaling makes the step of an end equal to one. Its decimal digits then propose an integer, and one exact difference
//! proves it the right neighbour (´alg:pnwidth:digits´). So the step never has to be a number, and only the last test of
//! a pair orders two nearly equal fractions, a dear call. In return the scaled end has to fit. If the odd part of its
//! denominator comes within b bits of 4,096, this route can stop with `size` (´conv:pnwidth:digits´).
use super::super::arithmetic::verifier as exact;
use super::super::values::{Origin, Pair};
use super::{Account, Fault, FaultKind, Number, epoch, mistake};
use crate::epoch::reason::Reason;
use std::borrow::Cow;
use std::cmp::Ordering;

type Answer<T> = Result<T, Fault>;

/// The powers 2ʲ of one pass with j ≥ 0. A negative exponent divides by one of them.
pub(in crate::epoch) struct Powers {
    capacity: usize,
    entries: Vec<(u32, Number)>,
}

impl Powers {
    pub(in crate::epoch) const fn new(capacity: usize) -> Self {
        Self {
            capacity,
            entries: Vec::new(),
        }
    }

    /// Borrow hits. At capacity the caller owns a miss (´conv:pnwidth:digits´).
    fn get(&mut self, a: &mut Account, j: u32) -> Answer<Cow<'_, Number>> {
        a.visit()?;
        for (i, (key, _)) in self.entries.iter().enumerate() {
            a.visit()?;
            a.visit()?;
            if *key == j {
                return Ok(Cow::Borrowed(&self.entries[i].1));
            }
        }
        let value = power(a, j)?;
        if self.entries.len() == self.capacity {
            return Ok(Cow::Owned(value));
        }
        a.row::<(u32, Number)>()?;
        // Doubling the list would request rows that nobody has paid (´dec:pnfirst:charges´).
        self.entries.reserve_exact(1);
        let i = self.entries.len();
        self.entries.push((j, value));
        Ok(Cow::Borrowed(&self.entries[i].1))
    }
}

/// Up to 127 places the machine shifts one. Exact squares and doublings give the rest (´alg:pnwidth:door-cost´).
/// The decimal digits below only propose, so no grid rests on them.
pub(super) fn power(a: &mut Account, j: u32) -> Answer<Number> {
    let place = epoch("Epoch.trial");
    if j < u128::BITS {
        let value = 1_u128 << j;
        a.text(value.ilog10() as usize + 1)?;
        return Number::paid(&value.to_string(), a);
    }
    let half = power(a, j / 2)?;
    let square = exact::product(place, &half, &half, a)?;
    if j.is_multiple_of(2) {
        Ok(square)
    } else {
        exact::sum(place, &square, &square, a)
    }
}

/// Printed fractions, because `into_pair` has no account that could pay for a conversion.
pub(in crate::epoch) struct Digits(Number, Number);

impl Digits {
    pub(super) fn duplicate(&self, a: &mut Account) -> Answer<Self> {
        Ok(Self(Number::paid(self.0.text(), a)?, Number::paid(self.1.text(), a)?))
    }

    /// Only a mistake of Check itself divides by a range whose lower end is not positive (´arg:pnwidth:divisors´).
    pub(super) fn divisor(self, a: &mut Account) -> Answer<Self> {
        a.visit()?;
        if self.0.text().starts_with(['0', '-']) {
            return Err(*mistake(a, epoch("Epoch.trial")).fault);
        }
        Ok(self)
    }

    pub(in crate::epoch) fn into_pair(self) -> Pair {
        Pair {
            lower: self.0.into_fraction(),
            upper: self.1.into_fraction(),
        }
    }
}

fn parts(x: &Number) -> (&str, &str) {
    x.text().split_once('/').unwrap_or((x.text(), "1"))
}

/// Canonical naturals order by length, then by digits (´alg:pnwidth:fits´).
pub(super) fn compare(left: &str, right: &str, a: &mut Account) -> Answer<Ordering> {
    a.order(1, left.len().max(right.len()))?;
    Ok((left.len(), left).cmp(&(right.len(), right)))
}

/// Twice the number and a carry of at most two.
fn double(digits: &mut [u8], mut carry: u8) {
    for digit in digits.iter_mut().rev() {
        let next = *digit * 2 + carry;
        *digit = next % 10;
        carry = next / 10;
    }
}

/// Divide in decimal digits until b binary ones are known, from the first one that is not zero. This gives k and the
/// integer below or above x/2ᵏ⁺¹⁻ᵇ, a proposal without any proof (´dec:pninside:exact´).
/// The longest component has 1234 digits, and one more holds a doubled remainder or divisor.
fn propose(a: &mut Account, x: &Number, b: u32, up: bool) -> Answer<(i32, Number)> {
    let (top, bottom) = parts(x);
    let width = top.len().max(bottom.len()) + 1;
    let words = (width as u64).div_ceil(8);
    let (mut rest, mut divisor, mut multiple) = ([0; 1235], [0; 1235], [0; 44]);
    // Two texts to fill in, the comparison that ends the first loop and the last look at the remainder.
    a.debit(0, 0, 4 * words)?;
    for (digits, text) in [(&mut rest, top), (&mut divisor, bottom)] {
        for (slot, byte) in digits.iter_mut().rev().zip(text.bytes().rev()) {
            *slot = byte - b'0';
        }
    }
    let rest = &mut rest[1235 - width..];
    let divisor = &mut divisor[1235 - width..];
    let mut k = -1;
    while rest >= divisor {
        a.debit(0, 0, 1 + 2 * words)?;
        double(divisor, 0);
        k += 1;
    }
    let mut taken = 0;
    while taken < b {
        a.debit(0, 0, 1 + 3 * words + 6)?;
        double(rest, 0);
        let bit = u8::from(rest >= divisor);
        if bit == 1 {
            let mut borrow = 0;
            for (left, digit) in rest.iter_mut().zip(divisor.iter()).rev() {
                let next = 10 + *left - digit - borrow;
                *left = next % 10;
                borrow = u8::from(next < 10);
            }
        }
        if taken == 0 && bit == 0 {
            k -= 1;
        } else {
            taken += 1;
            let above = up && taken == b && rest.iter().any(|&digit| digit != 0);
            double(&mut multiple, bit + u8::from(above));
        }
    }
    let first = multiple.iter().take_while(|digit| **digit == 0).count();
    a.text(multiple.len() - first)?;
    let spelling: String = multiple[first..].iter().map(|digit| char::from(b'0' + digit)).collect();
    Ok((k, Number::paid(&spelling, a)?))
}

/// Multiply by 2ᵉ. Only next to 2⁻⁴⁰⁹⁵ can e exceed the exponent of a number, and then two steps are needed.
fn shift(a: &mut Account, powers: &mut Powers, x: &Number, e: i32) -> Answer<Number> {
    let place = epoch("Epoch.trial");
    let part = e.clamp(-4095, 4095);
    let power = powers.get(a, part.unsigned_abs())?;
    let moved = if part < 0 {
        exact::quotient(place, x, &power, a)?
    } else {
        exact::product(place, x, &power, a)?
    };
    if part == e {
        Ok(moved)
    } else {
        shift(a, powers, &moved, e - part)
    }
}

/// Prove that the integer is the wanted neighbour of x/2ᵏ⁺¹⁻ᵇ and scale it back (´alg:pnwidth:digits´).
/// Their distance is zero or a proper fraction, so no multiple lies between them. An integer from 2ᵇ⁻¹ to 2ᵇ proves the
/// step, since at 2ᵇ the end is 2ᵏ⁺¹ and the next step gives the same. Only an upper end that rises to 2ᵇ⁻¹ belongs to a
/// finer one.
fn prove(a: &mut Account, powers: &mut Powers, b: u32, x: &Number, near: (i32, &Number), up: bool) -> Answer<Number> {
    let place = epoch("Epoch.trial");
    let (scale, multiple) = near;
    let e = b.cast_signed() - 1 - scale;
    let least = compare(multiple.text(), powers.get(a, b - 1)?.text(), a)?;
    let most = compare(multiple.text(), powers.get(a, b)?.text(), a)?;
    let scaled = shift(a, powers, x, e)?;
    a.visit()?;
    let (high, low) = if up { (multiple, &scaled) } else { (&scaled, multiple) };
    let gap = exact::difference(place, high, low, a)?;
    let (part, whole) = parts(&gap);
    let beyond = part.starts_with('-') || compare(part, whole, a)?.is_ge();
    if beyond || least.is_lt() || most.is_gt() || (up && least.is_eq() && part != "0") {
        return Err(*mistake(a, place).fault);
    }
    shift(a, powers, multiple, -e)
}

fn round(a: &mut Account, powers: &mut Powers, b: u32, x: &Number, up: bool) -> Answer<Number> {
    let place = epoch("Epoch.trial");
    a.order(1, x.text().len())?;
    if x.text() == "0" {
        return Number::paid("0", a);
    }
    let (k, multiple) = propose(a, x, b, up)?;
    // The scaled numbers could still fit, and an upper end would rise to 2⁻⁴⁰⁹⁵ (´alg:pnwidth:digits´).
    if k < -4095 {
        return Err(Fault {
            origin: Origin::Backend,
            ..a.fault(FaultKind::Unsupported, place, Reason::SIZE)
        });
    }
    prove(a, powers, b, x, (k, &multiple), up)
}

pub(in crate::epoch) fn enclose(a: &mut Account, powers: &mut Powers, b: u32, ends: (&Number, &Number)) -> Answer<Digits> {
    let low = round(a, powers, b, ends.0, false)?;
    let high = round(a, powers, b, ends.1, true)?;
    let place = epoch("Epoch.trial");
    if exact::order(place, &low, &high, a)?.is_gt() {
        return Err(*mistake(a, place).fault);
    }
    Ok(Digits(low, high))
}

pub(in crate::epoch) fn sum(a: &mut Account, powers: &mut Powers, b: u32, terms: &[&Digits]) -> Answer<Digits> {
    let place = epoch("Epoch.trial");
    let mut side = |upper: bool| {
        let mut total = Number::paid("0", a)?;
        for term in terms {
            a.visit()?;
            total = exact::sum(place, &total, if upper { &term.1 } else { &term.0 }, a)?;
        }
        Ok::<_, Fault>(total)
    };
    let ends = (side(false)?, side(true)?);
    enclose(a, powers, b, (&ends.0, &ends.1))
}

pub(in crate::epoch) fn product(a: &mut Account, powers: &mut Powers, b: u32, x: &Digits, y: &Digits) -> Answer<Digits> {
    let place = epoch("Epoch.trial");
    let low = exact::product(place, &x.0, &y.0, a)?;
    let high = exact::product(place, &x.1, &y.1, a)?;
    enclose(a, powers, b, (&low, &high))
}

pub(in crate::epoch) fn quotient(a: &mut Account, powers: &mut Powers, b: u32, x: &Digits, y: &Digits) -> Answer<Digits> {
    let place = epoch("Epoch.trial");
    let low = exact::quotient(place, &x.0, &y.1, a)?;
    let high = exact::quotient(place, &x.1, &y.0, a)?;
    enclose(a, powers, b, (&low, &high))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::{account::Limits, values::Operation};

    fn account() -> Account {
        let mut a = Account::new(
            Operation::Check,
            Limits {
                read: 0,
                storage: u64::MAX,
                work: u64::MAX,
            },
        );
        a.open().unwrap();
        a
    }

    /// Claim: One slot serves a hit without storage or a loan and a miss without eviction (´verif:pnwidth:digit-limits´).
    /// Evidence: The first entry pays its row and its digit twice, as written and as kept, and requests no second row.
    /// A fresh account sees only the hit. The miss needs a square and a doubling and has to leave the entry alone.
    /// ´claim:pnwidth:check-power-hit´
    /// ´test:unit:check-power-hit´
    #[test]
    fn check_power_hit() {
        let mut powers = Powers::new(1);
        let mut a = account();
        let before = a.usage().storage;
        assert_eq!(powers.get(&mut a, 3).unwrap().text(), "8");
        assert_eq!(a.usage().storage - before, size_of::<(u32, Number)>() as u64 + 2);
        assert_eq!(powers.entries.capacity(), 1);
        let mut hit = account();
        let before = hit.usage();
        assert_eq!(powers.get(&mut hit, 3).unwrap().text(), "8");
        assert_eq!(hit.usage().storage, before.storage);
        assert_eq!(hit.usage().work - before.work, 3);
        assert_eq!(hit.reply(()).receipt.child_work, 0);
        let miss = powers.get(&mut account(), 129).unwrap().into_owned();
        assert_eq!(miss.text(), "680564733841876926926749214863536422912");
        assert_eq!(powers.entries.len(), 1);
        assert_eq!(powers.entries[0].0, 3);
    }

    /// Claim: No wrong proposal becomes an end, and no reversed pair an answer (´verif:pnwidth:digit-limits´).
    /// Evidence: In steps of 1/32 a third is 32/3, so 5/16 and 11/32 enclose it. There 3/8 is two steps away, and either
    /// neighbour fails for the other side. In steps of 1/16 the neighbours 5/16 and 3/8 have three digits, and in steps of
    /// 1/64 they have five. In steps of 1/8 the end 29/32 would rise to one, past 15/16.
    /// ´claim:pnwidth:check-digit-proof´
    /// ´test:unit:check-digit-proof´
    #[test]
    fn check_digit_proof() {
        let a = &mut account();
        let place = epoch("Epoch.trial");
        let powers = &mut Powers::new(0);
        for (x, scale, multiple, up, expected) in [
            ("1/3", -2, "10", false, Some("5/16")),
            ("1/3", -2, "11", true, Some("11/32")),
            ("1/3", -2, "12", true, None),
            ("1/3", -2, "11", false, None),
            ("1/3", -2, "10", true, None),
            ("1/3", -1, "5", false, None),
            ("1/3", -1, "6", true, None),
            ("1/3", -3, "21", false, None),
            ("29/32", 0, "8", true, None),
        ] {
            let number = Number::paid(x, a).unwrap();
            let integer = Number::paid(multiple, a).unwrap();
            match prove(a, powers, 4, &number, (scale, &integer), up) {
                Ok(end) => assert_eq!(Some(end.text()), expected, "{multiple} for {x}"),
                Err(fault) => {
                    assert_eq!(expected, None, "{multiple} for {x}");
                    assert_eq!((fault.place, fault.predicate.code()), (place, "identity"));
                }
            }
        }
        let (one, zero) = (Number::paid("1", a).unwrap(), Number::paid("0", a).unwrap());
        let Err(refusal) = enclose(a, powers, 4, (&one, &zero)) else {
            panic!("accepted [1,0]");
        };
        assert_eq!((refusal.place, refusal.predicate.code()), (place, "identity"));
    }
}
