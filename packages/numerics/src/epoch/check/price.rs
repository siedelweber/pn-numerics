//! Check's own choice of the ideal next wall, at zero width (´alg:pnwidth:price´) and above (´alg:pnwidth:probe´).

use super::super::arithmetic::verifier::{difference, gain, order, product, quotient, read, sum};
use super::super::grid::Direction;
use super::super::values::{Choice, GainComparison, RangeSupport};
use super::acts::declared;
use super::fence::outward;
use super::{
    Account, Check, Checked, Comparison, FaultKind, Fraction, Key, Number, Place, Quantity, Relation, Tested, Value, Verdict,
    computed, epoch, field, literal, mistake, number,
};
use crate::epoch::reason::Reason;
use Relation::{GreaterEqual, LessEqual};

/// Only a proof against the entire rounded pair can end refinement early (´alg:pnwidth:compare´).
pub(in crate::epoch) fn compare(
    account: &mut Account,
    pair: Option<(&Number, &Number)>,
    relation: &Relation,
    target: &Number,
    bits: u32,
) -> Checked<Option<Verdict>> {
    let place = field("present.wall");
    let Some((a, c)) = pair else {
        if bits < 144 {
            return Ok(None);
        }
        return Err(account
            .fault(
                FaultKind::PrecisionExhausted(160),
                epoch("Epoch.expression"),
                Reason::PRECISION,
            )
            .into());
    };
    if order(place, a, c, account)?.is_gt() {
        return Err(mistake(account, place));
    }
    let lower = order(place, a, target, account)?;
    let upper = order(place, c, target, account)?;
    let (passes, fails) = match relation {
        LessEqual => (upper.is_le(), lower.is_gt()),
        GreaterEqual => (lower.is_ge(), upper.is_lt()),
        Relation::Less | Relation::Greater => return Err(mistake(account, place)),
    };
    if passes {
        Ok(Some(Verdict::Pass))
    } else if fails {
        Ok(Some(Verdict::Fail))
    } else {
        Ok((bits == 144).then_some(Verdict::Indecisive))
    }
}

/// Checked declarations at the old boundary (´alg:pnset:price´).
pub(in crate::epoch) struct Limits<'a> {
    pub absolute: &'a Fraction,
    pub relative: &'a Fraction,
    pub band: &'a Fraction,
    pub margin: &'a Fraction,
}

impl<'a> From<&'a super::Causes> for Limits<'a> {
    fn from(causes: &'a super::Causes) -> Self {
        Self {
            absolute: &causes.controller.absolute_cap.number,
            relative: &causes.controller.relative_cap.number,
            band: &causes.controller.deadband.number,
            margin: &causes.standing_rules.margin.number,
        }
    }
}

/// D, the lesser of both step caps at the current wall (´alg:pnset:price´).
pub(super) fn distance(account: &mut Account, place: Place, w: &Number, limits: &Limits<'_>) -> Checked<Number> {
    let rate = read(place, limits.relative, account)?;
    let relative = product(place, w, &rate, account)?;
    let absolute = read(place, limits.absolute, account)?;
    Ok(if order(place, &relative, &absolute, account)?.is_le() {
        relative
    } else {
        absolute
    })
}

/// One divided by the factor of the fence, which is formed again here because a size that is too large stops at the wall
/// (´alg:pnwidth:four-factor´).
pub(super) fn target(account: &mut Account, depth: usize, width: &Number, margin: &Fraction) -> Checked<Number> {
    let place = field("present.wall");
    let scale = literal(account, place, if depth == 4 { "15/4" } else { "2" })?;
    let margin = read(place, margin, account)?;
    let full = product(place, &scale, &margin, account)?;
    let scaled = product(place, &full, width, account)?;
    let one = literal(account, place, "1")?;
    Ok(quotient(place, &one, &scaled, account)?)
}

impl Check {
    /// The fence has paid the scratch. Only the deciding round enters the finding (´alg:pnwidth:show´).
    fn probe(&mut self, now: &Key, wall: &Number, relation: Relation, target: &Number) -> Checked<Verdict> {
        let (verdict, comparison) = self.gain_test(now, wall, relation, target)?;
        self.witness(Comparison::Gain(comparison))?;
        Ok(verdict)
    }

    /// The caller pays for its row when it lists the test or retains a cut (´conv:pnwidth:cuts´).
    pub(super) fn gain_test(
        &mut self,
        now: &Key,
        wall: &Number,
        relation: Relation,
        target: &Number,
    ) -> Checked<(Verdict, Box<GainComparison>)> {
        let place = field("present.wall");
        let account = &mut self.account;
        for (bits, step) in [
            (48, "1/281474976710656"),
            (80, "1/1208925819614629174706176"),
            (144, "1/22300745198530623141535718272648361505980416"),
        ] {
            account.visit()?;
            let rounded = if let Some(pair) = gain(wall, bits + 16, account)? {
                let lower = read(place, &pair.lower, account)?;
                let upper = read(place, &pair.upper, account)?;
                let step = literal(account, place, step)?;
                let a = outward(account, place, &lower, &step, false)?;
                let c = outward(account, place, &upper, &step, true)?;
                Some((a, c))
            } else {
                None
            };
            let ends = rounded.as_ref().map(|(a, c)| (a, c));
            let verdict = compare(account, ends, &relation, target, bits)?;
            // A missing pair never has a verdict.
            let (Some(verdict), Some((a, c))) = (verdict, rounded) else {
                continue;
            };
            account.row::<GainComparison>()?;
            account.text(wall.text().len())?;
            let wall = account.value(&Quantity::Ratio, now, now, wall.clone().into_fraction())?;
            let left = RangeSupport {
                quantity: Quantity::Ratio,
                boundary: account.keep(now)?,
                vintage: account.keep(now)?,
                lower: a.into_fraction(),
                upper: c.into_fraction(),
            };
            account.text(target.text().len())?;
            let right = account.value(&Quantity::Ratio, now, now, target.clone().into_fraction())?;
            let comparison = Box::new(GainComparison {
                wall,
                left,
                relation,
                right,
                verdict: verdict.clone(),
            });
            return Ok((verdict, comparison));
        }
        Err(mistake(account, place))
    }

    fn at_most(&mut self, now: &Key, a: &Number, b: &Number) -> Checked<bool> {
        let account = &mut self.account;
        let passes = order(field("present.wall"), a, b, account)?.is_le();
        account.text(a.text().len())?;
        let left = computed(account, now, a.clone())?;
        account.text(b.text().len())?;
        let right = computed(account, now, b.clone())?;
        let verdict = if passes { Verdict::Pass } else { Verdict::Fail };
        self.witness(Comparison::Tested(Tested {
            subject: None,
            left,
            relation: LessEqual,
            right,
            verdict,
        }))?;
        Ok(passes)
    }

    /// At zero width the floor is the target (´alg:pnwidth:price´).
    /// Keep the first paid test even if forming the second edge stops (´alg:pnwidth:show´).
    pub(super) fn zero_width(&mut self, wall: &Value, floor: &Value, limits: &Limits<'_>) -> Checked<Choice> {
        let place = field("present.wall");
        let now = &wall.boundary;
        let account = &mut self.account;
        let w = number(account, place, wall)?;
        let band = read(place, limits.band, account)?;
        let half_band = product(place, &band, &w, account)?;
        let lower = difference(place, &w, &half_band, account)?;
        let minimum = number(account, place, floor)?;
        let below = self.at_most(now, &lower, &minimum)?;
        let account = &mut self.account;
        let upper = sum(place, &w, &half_band, account)?;
        let above = self.at_most(now, &minimum, &upper)?;
        if below && above {
            return self.chosen("hold", w);
        }
        // The declarations have shown F ≤ w, so outside the band the target lies below it.
        let account = &mut self.account;
        let step = distance(account, place, &w, limits)?;
        let cap = difference(place, &w, &step, account)?;
        if self.at_most(now, &cap, &minimum)? {
            self.chosen("floor", minimum)
        } else {
            self.chosen("cap", cap)
        }
    }

    /// Follow (´tab:pnwidth:probe´) from H. A supplied support can select zero although the fence holds, so nothing is
    /// known about the side of the target and each edge needs its own proof (´alg:pnwidth:probe´).
    pub(in crate::epoch) fn choose(
        &mut self,
        depth: usize,
        width: &Fraction,
        wall: &Value,
        limits: &Limits<'_>,
    ) -> Checked<Choice> {
        let place = field("present.wall");
        let now = &wall.boundary;
        let account = &mut self.account;
        let w = number(account, place, wall)?;
        let width = read(place, width, account)?;
        let target = target(account, depth, &width, limits.margin)?;
        let band = read(place, limits.band, account)?;
        let half_band = product(place, &band, &w, account)?;
        let upper = sum(place, &w, &half_band, account)?;
        // Only a step down can end at the floor. Without one the step goes up.
        let floor = match self.probe(now, &upper, LessEqual, &target)? {
            Verdict::Indecisive => return self.undecided(),
            Verdict::Fail => None,
            Verdict::Pass => {
                let account = &mut self.account;
                let lower = difference(place, &w, &half_band, account)?;
                let minimum = literal(account, place, "3/37")?;
                if self.at_most(now, &lower, &minimum)? {
                    return self.chosen("hold", w);
                }
                match self.probe(now, &lower, GreaterEqual, &target)? {
                    Verdict::Pass => return self.chosen("hold", w),
                    Verdict::Indecisive => return self.undecided(),
                    Verdict::Fail => Some(minimum),
                }
            }
        };
        let account = &mut self.account;
        let step = distance(account, place, &w, limits)?;
        // The target lies strictly beyond the edge, so a step that ends no later than the edge needs no gain.
        let clipped = self.at_most(now, &step, &half_band)?;
        let account = &mut self.account;
        let cap = if floor.is_none() {
            sum(place, &w, &step, account)?
        } else {
            difference(place, &w, &step, account)?
        };
        if clipped {
            return self.chosen("cap", cap);
        }
        let direction = if floor.is_none() { Direction::Up } else { Direction::Down };
        let (branch, ideal, relation) = if let Some(minimum) = floor {
            if self.at_most(now, &cap, &minimum)? {
                ("floor", minimum, LessEqual)
            } else {
                ("cap", cap, LessEqual)
            }
        } else {
            ("cap", cap, GreaterEqual)
        };
        match self.probe(now, &ideal, relation, &target)? {
            Verdict::Pass => self.chosen(branch, ideal),
            Verdict::Indecisive => self.undecided(),
            Verdict::Fail => Ok(Choice::Inverse {
                branch: declared(&mut self.account, "inverse")?,
                direction,
                target: target.into_fraction(),
            }),
        }
    }

    fn chosen(&mut self, name: &str, ideal: Number) -> Checked<Choice> {
        Ok(Choice::Chosen {
            branch: declared(&mut self.account, name)?,
            ideal: ideal.into_fraction(),
        })
    }

    fn undecided(&mut self) -> Checked<Choice> {
        Ok(Choice::Undecided(self.copy_last(field("present.wall"))?))
    }

    pub(super) fn copy_last(&mut self, place: Place) -> Checked<Comparison> {
        let Some(last) = self.evidence.last() else {
            return Err(mistake(&self.account, place));
        };
        Ok(self.account.copy(last)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epoch::account::{Limits, Phase};
    use crate::epoch::fixtures::{key, value};

    const MIDPOINT: &str = "66296921257152162856580254805021263191420645/44601490397061246283071436545296723011960832";

    fn opened(storage: u64) -> Check {
        let mut check = Check::new(Limits {
            read: u64::MAX,
            storage,
            work: u64::MAX,
        });
        check.account.open().unwrap();
        check.account.phase(Phase::Verification);
        check
    }

    fn last_cell(check: &mut Check, now: &Key) -> Checked<Verdict> {
        let place = field("present.wall");
        let wall = literal(&mut check.account, place, "63/740")?;
        let target = literal(&mut check.account, place, MIDPOINT)?;
        check.probe(now, &wall, LessEqual, &target)
    }

    /// Claim: Only the last rounded pair is shown, and the comparison and its copy are each paid (´alg:pnwidth:show´).
    /// Evidence: The midpoint of the last cell at H in (´verif:pnwidth:overlap´) survives all three rounds.
    /// A premature answer shows a wider pair. A free copy would succeed even a byte short. The copy pays for the whole
    /// comparison in one walk. The comparison itself owes as much without its two ends, which were paid when they were
    /// rounded. With exactly this amount missing, all calculations are still paid and nothing is shown.
    /// ´claim:pnwidth:gain-copy´
    /// ´test:unit:gain-copy´
    #[test]
    fn gain_copy() {
        let now = key(Key::BOUNDARY, "today");
        let mut check = opened(u64::MAX);
        let Ok(verdict) = last_cell(&mut check, &now) else {
            panic!("the final cell at H stopped");
        };
        assert_eq!(verdict, Verdict::Indecisive);
        let [Comparison::Gain(row)] = check.evidence.as_slice() else {
            panic!("expected just the last comparison, got {:?}", check.evidence);
        };
        assert_eq!(row.wall, value(Quantity::Ratio, "63/740", &now, &now));
        assert_eq!(row.right, value(Quantity::Ratio, MIDPOINT, &now, &now));
        assert_eq!(
            row.left.lower.0,
            "16574230314288040714145063701255315797855161/11150372599265311570767859136324180752990208"
        );
        assert_eq!(
            row.left.upper.0,
            "33148460628576081428290127402510631595710323/22300745198530623141535718272648361505980416"
        );
        let ends = (row.left.lower.0.len() + row.left.upper.0.len()) as u64;

        let before = check.account.usage();
        let Ok(Choice::Undecided(copy)) = check.undecided() else {
            panic!("the comparison was lost");
        };
        assert_eq!(check.evidence, [copy]);
        let after = check.account.usage();
        assert_eq!(after.work - before.work, 1);
        let copied = after.storage - before.storage;

        let calculated = before.storage - (copied - ends);
        let mut unpaid = opened(calculated);
        let Err(stop) = last_cell(&mut unpaid, &now) else {
            panic!("the comparison was not paid in full");
        };
        assert_eq!((stop.fault.reason.code(), stop.fault.spent.storage), ("limit", calculated));
        assert_eq!(unpaid.evidence, []);

        let mut short = opened(copied - 1 + 131_072);
        short.evidence = check.evidence;
        let Err(stop) = short.undecided() else {
            panic!("one byte short paid for a second gain");
        };
        assert_eq!(stop.fault.reason.code(), "limit");
        assert_eq!(short.evidence.len(), 1);
    }
}
