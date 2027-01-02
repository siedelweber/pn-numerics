//! Check proves the image that a record claims for everybody, with a point or without one (´alg:pnwidth:read´),
//! (´alg:pnwidth:constant-in´). The call asks for this after it has read the rows and before it tests the standings.
//!
//! Check's own pairs only prove or refute a claim. The standings come from the claimed ends (´arg:pnwidth:image´).

use super::super::values::{Cell, Pair};
use super::books::keep_list;
use super::digits::Powers;
use super::fence::{at_most, precision};
use super::hop::{Mass, advance, finish, start};
use super::recover::{intersect, recover};
use super::scores::{Roots, bases, tilt};
use super::{
    Account, Check, Checked, Fault, FindingState, Fraction, Key, Number, Verdict, at, computed, computed_range, epoch, invalid,
    mistake, record,
};
use crate::epoch::reason::Reason;

/// One validated row in Actor order (´alg:pnwidth:trial-values´).
pub(in crate::epoch) struct Claim<'a> {
    pub actor: &'a Key,
    pub image: &'a Pair,
}

/// What one pass takes from the frozen epoch, people in Actor order, and the depth masses hop by hop. The fence has
/// reserved the scratch for its questions (´alg:pnwidth:reserve´).
pub(in crate::epoch) struct Map<'a> {
    /// The call always brings them. Without them the own base and every factor are one.
    pub factors: Option<&'a super::Factors<'a>>,
    pub actors: &'a [&'a Key],
    pub cells: &'a [&'a Cell],
    pub masses: &'a [Mass<'a>],
    pub hops: &'a [Fraction],
    pub u: &'a Fraction,
    pub wall: &'a Fraction,
    pub strength: &'a Fraction,
}

/// The reduced ranges of the standings, and the pairs of the round that proved every claim.
#[derive(Debug, PartialEq)]
pub(in crate::epoch) struct Proved {
    pub ranges: Vec<Pair>,
    pub pairs: Vec<Pair>,
}

/// Lay the hulls over a whole pass (´alg:pnwidth:clip´).
pub(in crate::epoch) fn clip(a: &mut Account, hulls: &[Pair], raw: &[Pair]) -> Result<Vec<Pair>, Fault> {
    clipped(a, hulls, raw.iter())
}

// The ranges are those of a pass or the published ones of a constant image (´alg:pnwidth:constant-in´).
fn clipped<'a>(a: &mut Account, hulls: &[Pair], ranges: impl Iterator<Item = &'a Pair>) -> Result<Vec<Pair>, Fault> {
    let mut pairs = keep_list(a, hulls.len())?;
    for (hull, pair) in hulls.iter().zip(ranges) {
        a.visit()?;
        let ends = (Number::paid(&pair.lower.0, a)?, Number::paid(&pair.upper.0, a)?);
        pairs.push(intersect(a, hull, ends)?);
    }
    Ok(pairs)
}

/// One pass over all hops before the hulls, or nothing if a scalar was insufficient. Without a point the bases are the
/// scores of every hop (´alg:pnwidth:map-four´). Bases, powers and activations end with the pass, because Check makes only
/// one at each b (´conv:pnwidth:proof´).
pub(in crate::epoch) fn raw(
    a: &mut Account,
    map: &Map<'_>,
    b: u32,
    point: Option<&[Fraction]>,
) -> Result<Option<Vec<Pair>>, Fault> {
    a.visit()?;
    // How many pairs of people score is not known yet. Everybody does at home, so this stays within n+E+D
    // (´conv:pnwidth:digits´).
    let mut powers = Powers::new(2 * map.actors.len() + 1);
    let Some(bases) = bases(a, &mut powers, b, map.actors, map.cells, map.factors)? else {
        return Ok(None);
    };
    let mut rolling = start(a, &mut powers, b, map.u, map.masses)?;
    let mut roots = Roots::default();
    let trial = point
        .map(|z| Number::paid(&map.strength.0, a).map(|strength| (z, strength)))
        .transpose()?;
    for mass in map.hops {
        let tilted;
        let scores = if let Some((point, strength)) = &trial {
            let Some(next) = tilt(a, &mut powers, b, &bases, map.wall, point, &mut roots, strength)? else {
                return Ok(None);
            };
            tilted = next;
            &tilted
        } else {
            &bases
        };
        advance(a, &mut powers, b, &mut rolling, scores, mass)?;
    }
    let rows = finish(a, &mut powers, b, rolling)?;
    let mut pairs = keep_list(a, rows.len())?;
    for row in rows {
        a.visit()?;
        pairs.push(row.image.into_pair());
    }
    Ok(Some(pairs))
}

impl Check {
    /// Judge everybody in one round, the hulls without b or a pass at b. True proves every claim, false asks for the next
    /// round (´alg:pnwidth:read´).
    pub(super) fn judge(&mut self, now: &Key, b: Option<u32>, claims: &[Claim<'_>], own: Option<&[Pair]>) -> Checked<bool> {
        let last = b == Some(144);
        let Some(pairs) = own else {
            if last {
                return Err(precision(&self.account, epoch("Epoch.expression")));
            }
            return Ok(false);
        };
        let mut open = None;
        for (i, claim) in claims.iter().enumerate() {
            let a = &mut self.account;
            a.visit()?;
            // A person without a pair would otherwise pass unproved.
            let pair = pairs.get(i).ok_or_else(|| mistake(a, epoch("Epoch.trial")))?;
            let low = Number::paid(&claim.image.lower.0, a)?;
            let high = Number::paid(&claim.image.upper.0, a)?;
            let left = Number::paid(&pair.lower.0, a)?;
            let right = Number::paid(&pair.upper.0, a)?;
            let place = at(record("record.image"), i);
            // Both are due even if the first one refutes the claim (´alg:pnwidth:contain´).
            let verdicts = [
                at_most(a, place, (&low, &low), (&left, &right))?,
                at_most(a, place, (&left, &right), (&high, &high))?,
            ];
            if verdicts.contains(&Verdict::Fail) {
                self.show_image(now, claim, pair, verdicts)?;
                return Err(invalid(&self.account, place, Reason::SUPPORT, FindingState::Contradicted));
            }
            if open.is_none() && verdicts.contains(&Verdict::Indecisive) {
                open = Some((claim, pair, verdicts));
            }
        }
        let Some((claim, pair, verdicts)) = open else {
            return Ok(true);
        };
        if last {
            self.show_image(now, claim, pair, verdicts)?;
            return Err(precision(&self.account, epoch("Epoch.trial")));
        }
        Ok(false)
    }

    /// The Actor, then each comparison as soon as it is paid for (´conv:pnwidth:box´).
    fn show_image(&mut self, now: &Key, claim: &Claim<'_>, pair: &Pair, [lower, upper]: [Verdict; 2]) -> Checked {
        self.subject = Some(self.account.keep(claim.actor)?);
        for (end, verdict, second) in [(&claim.image.lower, lower, false), (&claim.image.upper, upper, true)] {
            let a = &mut self.account;
            let value = Number::paid(&end.0, a)?;
            let exact = computed(a, now, value)?;
            let left = Number::paid(&pair.lower.0, a)?;
            let right = Number::paid(&pair.upper.0, a)?;
            let range = computed_range(a, now, left, right)?;
            let (left, right) = if second { (range, exact) } else { (exact, range) };
            self.less_equal(left, right, verdict)?;
        }
        Ok(())
    }

    /// Prove every claim, by the hulls alone or by a pass, and recover the standings from the stated ends. A Trial brings
    /// its points and the published upper end q of the accepted fence (´alg:pnwidth:recover´). Without them the image is
    /// the standing itself, and its ends only meet the hulls (´alg:pnwidth:constant-in´).
    pub(super) fn prove(
        &mut self,
        now: &Key,
        map: &Map<'_>,
        hulls: &[Pair],
        trial: Option<(&Fraction, &[Fraction], &Fraction)>,
        claims: &[Claim<'_>],
    ) -> Checked<Proved> {
        // A person without a claim would drop out of every round unseen.
        let count = map.actors.len();
        let points = trial.map_or(count, |(_, points, _)| points.len());
        if [claims.len(), hulls.len(), map.masses.len(), points] != [count; 4] {
            return Err(mistake(&self.account, epoch("Epoch.trial")));
        }
        let mut proof = None;
        if self.judge(now, None, claims, Some(hulls))? {
            let mut pairs = keep_list(&mut self.account, hulls.len())?;
            for hull in hulls {
                self.account.visit()?;
                pairs.push(self.account.keep(hull)?);
            }
            proof = Some(pairs);
        } else {
            let point = trial.map(|(_, points, _)| points);
            for b in [48, 80, 144] {
                let a = &mut self.account;
                let own = raw(a, map, b, point)?.map(|raw| clip(a, hulls, &raw)).transpose()?;
                if self.judge(now, Some(b), claims, own.as_deref())? {
                    proof = own;
                    break;
                }
            }
        }
        let a = &mut self.account;
        // The last round proves everybody or stops.
        let pairs = proof.ok_or_else(|| mistake(a, epoch("Epoch.trial")))?;
        let ranges = if let Some((q, points, margin)) = trial {
            let mut rows = keep_list(a, claims.len())?;
            for ((hull, claim), point) in hulls.iter().zip(claims).zip(points) {
                a.visit()?;
                rows.push((hull, point, claim.image));
            }
            recover(a, q, margin, &rows)?.1
        } else {
            // The published ends count, even where the own pairs are sharper (´inv:evidence:supplied-verdict´).
            clipped(a, hulls, claims.iter().map(|claim| claim.image))?
        };
        Ok(Proved { ranges, pairs })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::{
        account::Limits,
        fixtures::{fraction, key},
    };

    /// Claim: Nobody is proved without a pair or left out without a claim, and a claim that 48 leaves open is proved by the
    /// pass at 80, whose pairs come back (´alg:pnwidth:read´).
    /// Evidence: With one hull for two people A passes and B has to stop the round, where a shorter walk would prove both.
    /// With one claim for two hulls the hulls alone would prove A and end the proof without B.
    /// On the epoch of (´verif:pnwidth:own-image´) B's claim lies one unit of 2⁻⁴⁹ inside both ends of the pair at 48. The
    /// same steps in exact fractions give the pair at 80, wherever the four steps of the activation lie. A round that
    /// repeats 48, takes a scalar at another b or returns an earlier pair stays open or gives other ends. A's hull is one
    /// point that no rounded quotient hits, so A also needs the hull over the pass.
    /// ´claim:pnwidth:check-second-round´
    /// ´test:unit:check-second-round´
    #[test]
    fn check_second_round() {
        let (a, b) = (key(Key::ACTOR, "A"), key(Key::ACTOR, "B"));
        let cell = |author: &Key, recipient: &Key, act| Cell {
            author: author.clone(),
            acts: vec![key(Key::ACT, act)],
            recipient: recipient.clone(),
            coordinates: vec![],
        };
        let pair = |lower, upper| Pair {
            lower: fraction(lower),
            upper: fraction(upper),
        };
        let [one, most, least] = ["1", "3/5", "2/5"].map(fraction);
        let map = Map {
            factors: None,
            actors: &[&a, &b],
            cells: &[&cell(&a, &a, "a"), &cell(&b, &b, "b"), &cell(&a, &b, "c")],
            masses: &[
                Mass {
                    balance: &fraction("3"),
                    count: &fraction("5"),
                    emission: &most,
                },
                Mass {
                    balance: &least,
                    count: &one,
                    emission: &least,
                },
            ],
            hops: std::slice::from_ref(&one),
            u: &one,
            wall: &one,
            strength: &one,
        };
        let hulls = [pair("3/5", "3/5"), pair("2/5", "3/5")];
        let inside = pair("139707244779579/281474976710656", "279414489559173/562949953421312");
        let points = ["3/5", "2/5"].map(fraction);
        let claims = [(&a, &hulls[0]), (&b, &inside)].map(|(actor, image)| Claim { actor, image });
        let mut check = Check::new(Limits {
            read: 0,
            storage: 1 << 30,
            work: u64::MAX,
        });
        check.account.open().unwrap();
        let now = key(Key::BOUNDARY, "t");
        let short = check.judge(&now, None, &claims, Some(&hulls[..1]));
        assert!(
            short.is_err_and(|stop| stop.fault.reason == Reason::IDENTITY),
            "B passed without a pair"
        );
        let margin = fraction("5/4");
        let missing = check.prove(&now, &map, &hulls, Some((&one, &points, &margin)), &claims[..1]);
        assert!(
            missing.is_err_and(|stop| stop.fault.reason == Reason::IDENTITY),
            "B dropped out without a claim"
        );
        let Ok(proved) = check.prove(&now, &map, &hulls, Some((&one, &points, &margin)), &claims) else {
            panic!("the pass at 80 proved nothing");
        };
        let second = pair(
            "300019023671286964139987/604462909807314587353088",
            "1200076094685147856559963/2417851639229258349412352",
        );
        assert_eq!(proved.pairs, [hulls[0].clone(), second]);
    }

    /// Claim: The private pass encloses both old rates before clipping (´alg:pnwidth:zero´).
    /// Evidence: B sends one third of its half to A, so the two channels at A give (5/3)/(4/3), and B keeps rate two.
    /// A second emission, an inverted cell or a missing home score changes at least one quotient outside the rounded pair.
    /// ´claim:pnwidth:check-retained-rates´
    /// ´test:unit:check-retained-rates´
    #[test]
    fn check_retained_rates() {
        let (a, b) = (key(Key::ACTOR, "A"), key(Key::ACTOR, "B"));
        let cell = |author: &Key, recipient: &Key, act| Cell {
            author: author.clone(),
            acts: vec![key(Key::ACT, act)],
            recipient: recipient.clone(),
            coordinates: vec![],
        };
        let [one, two] = ["1", "2"].map(fraction);
        let map = Map {
            factors: None,
            actors: &[&a, &b],
            cells: &[&cell(&a, &a, "a"), &cell(&b, &b, "b"), &cell(&b, &a, "d")],
            masses: &[
                Mass {
                    balance: &fraction("3"),
                    count: &one,
                    emission: &fraction("0"),
                },
                Mass {
                    balance: &fraction("12"),
                    count: &two,
                    emission: &fraction("1/2"),
                },
            ],
            hops: std::slice::from_ref(&one),
            u: &fraction("3"),
            wall: &one,
            strength: &one,
        };
        let mut a = Account::new(
            super::super::Operation::Check,
            Limits {
                read: 0,
                storage: 1 << 30,
                work: u64::MAX,
            },
        );
        a.open().unwrap();
        let pairs = raw(&mut a, &map, 48, None).unwrap().unwrap();
        assert_eq!(pairs.len(), 2);
        for (pair, answer) in pairs.iter().zip(["5/4", "2"]) {
            let at = epoch("Epoch.trial");
            let low = Number::paid(&pair.lower.0, &mut a).unwrap();
            let high = Number::paid(&pair.upper.0, &mut a).unwrap();
            let exact = Number::paid(answer, &mut a).unwrap();
            assert!(super::super::verifier::order(at, &low, &exact, &mut a).unwrap().is_le());
            assert!(super::super::verifier::order(at, &high, &exact, &mut a).unwrap().is_ge());
        }
    }
}
