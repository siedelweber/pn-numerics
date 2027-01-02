//! Codes for programs and sentences for people, which a caller can put next to the witness (´conv:pnapi:copy´).

// Each constant below has both parts, so the compiler finds a code without a sentence. They are two references to fixed
// texts, which take the room of one text, because a finding pays for the size of its reason (´tab:pnfirst:charges´).
/// Why a call refused a place or left a comparison out. It has a code for a program and a sentence for a person. The sentence
/// says what is wrong and what to do, and holds for every place that gives this reason.
///
/// The constants below are all reasons of this release, in groups by what they are about. The name of a constant is its code
/// in capitals with `_` for a space, so `below floor` is [`Reason::BELOW_FLOOR`].
///
/// ```
/// use pn_numerics::{Fault, Reason};
///
/// fn missing(fault: &Fault) -> bool {
///     fault.reason == Reason::MISSING
/// }
///
/// fn advice(reason: Reason) -> &'static str {
///     match reason {
///         Reason::MISSING => "Fill in the missing entry.",
///         _ => reason.sentence(),
///     }
/// }
/// assert_eq!(advice(Reason::MISSING), "Fill in the missing entry.");
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Reason {
    code: &'static &'static str,
    sentence: &'static &'static str,
}

const _: () = assert!(size_of::<Reason>() == size_of::<&str>());

impl Reason {
    /// The short word for a program, such as `missing`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        self.code
    }

    /// What is wrong and what to do, for a person.
    #[must_use]
    pub const fn sentence(self) -> &'static str {
        self.sentence
    }
}

impl std::fmt::Display for Reason {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(self.sentence())
    }
}

// Each group is a block of its own, because its sentence then stands above its constants on the page.
macro_rules! reasons {
    ($($(#[$group:meta])+ $($name:ident: $code:literal => $sentence:literal,)+)+) => {
        $(
            $(#[$group])+
            impl Reason {
                $(
                    #[doc = concat!("`", $code, "`: ", $sentence)]
                    pub const $name: Self = Self {
                        code: &$code,
                        sentence: &$sentence,
                    };
                )+
            }
        )+

        #[cfg(test)]
        impl Reason {
            pub(crate) fn expected(code: &str) -> Self {
                match code {
                    $($($code => Self::$name,)+)+
                    _ => panic!("unknown expected reason {code}"),
                }
            }
        }
    };
}

reasons! {
    /// Rows, keys and numbers, in the facts as in the record.
    MISSING: "missing" =>
        "Something that is named or required here is missing, so supply what the brackets of the place or the witness show. The \
         description of the field says what belongs there.",
    EXTRA: "extra" =>
        "This field holds an entry or a form that nothing calls for, so leave out what the witness shows as supplied.",
    DUPLICATE: "duplicate" =>
        "The same key stands twice, so keep one of the two positions shown, the first of which can be in the earlier list.",
    KIND: "kind" =>
        "This key has a tag without a meaning or of another kind, so use the kind that the description of the field names.",
    QUANTITY: "quantity" =>
        "This number measures something else than this field, so state it as the quantity that the witness expects.",
    UNIT: "unit" =>
        "This unit is not the one in `frame.unit`, so state every amount and every price in that one.",
    USE: "use" =>
        "This number applies at another boundary than the witness expects, so check the number and its `boundary`.",
    VINTAGE: "vintage" =>
        "This number was fixed at the wrong boundary, so give the expected one or, for an earlier act, one before this epoch.",
    BOUNDARY: "boundary" =>
        "This entry names another boundary than its place requires, so check the boundary and whether the list is the right one.",
    SUCCESSOR: "successor" =>
        "This epoch and the next one have the same boundary, so give `frame.successor` a key of its own.",
    SPELLING: "spelling" =>
        "Write this number in lowest terms with plain digits, such as 3/37 or -1/2, and a count as a whole number.",
    SIZE: "size" =>
        "A number given here or calculated from it is too long for this release, so use numbers with fewer digits.",
    EDITION: "edition" =>
        "This release does not read the edition named here, so use a release that does or name an edition that it reads.",
    NAME: "name" =>
        "This release does not know the name that the witness shows, so use one from the description of the field.",
    RELATION: "relation" =>
        "This release requires another comparison than the witness shows, so use the one from the description of the field.",
    FORM: "form" =>
        "This release takes only complete acts and an empty `frame.overrides`, so it cannot use what the witness shows.",
    SETTING: "setting" =>
        "This release does not support this setting, so use a value that the description of the field allows.",
    BINDING: "binding" =>
        "The record was made from other facts than those given to Check, which the witness shows first, so find out which hold.",
    POSITIVE: "positive" =>
        "This number must be greater than zero, so check where it comes from.",
    NONNEGATIVE: "nonnegative" =>
        "This number must not be less than zero, so check where it comes from.",
    ORDER: "order" =>
        "The two numbers shown must change places or be corrected, because a `gross` covers its `debit`, strengths fall \
         and stay above zero, and a lower end is at most the upper one.",
    RANGE: "range" =>
        "This number lies outside its bounds, as the comparison beside it shows, so correct it. A coordinate lies between -1 and \
         1, `relative_cap` and `deadband` below 1 and `margin` above 1, and the shares of a family total exactly 1.",
    FLOOR: "floor" =>
        "This release has 3/37 as the floor of the wall, so declare that.",
    BELOW_FLOOR: "below floor" =>
        "The present wall lies below the floor of the controller, so correct `present.wall`.",
    PRICE: "price" =>
        "The supplied price is not `numeraire` times `wall`, so correct whichever of the three is wrong.",
    ZERO_LIMIT: "zero limit" =>
        "An exact price allows no error, so set the `limit` of this representation to zero or declare a grid.",
    GRID: "grid" =>
        "The present price or wall is no point of the declared grid, or the grid has no allowed point for the next price, so \
         check its `origin` and `quantum`.",

    /// The acts, the people and the sales.
    ANCHOR: "anchor" =>
        "The act named here does not register this profile for this person, or the profile has two people, so correct the row.",
    SOURCE: "source" =>
        "An act must start at its author, so give `source` and `author` the same key.",
    TARGET: "target" =>
        "A Registration must go to the profile that `frame.anchors` gives its author, so correct one of the two.",
    NO_EXACT_PRICE: "no exact price" =>
        "The next price can be bounded, but its exact value cannot be proved, so declare a grid in \
         `controller.next_representation`.",
    ENDPOINT: "endpoint" =>
        "This leg must end at the `target` of its act, so correct one of the two.",
    POSITION: "position" =>
        "A single leg has the position 0, and of two legs `A` has 0 and `T` has 1, so correct this position.",
    FAMILY: "family" =>
        "A sale names an Accept under `accept` and a Ratify under `ratify`, so name acts of these families.",
    PARTY: "party" =>
        "The seller writes the Accept and receives the Ratify, and the buyer does the reverse, so correct the sale or its acts.",
    BID: "bid" =>
        "Accept and Ratify must both refer to one Bid of this buyer for this item, so check their `act_references`.",

    /// The tests that decide whether an epoch can be written, and the next price.
    SOLVENCY: "solvency" =>
        "This person has received less than all their acts cost, so the epoch cannot be written with these acts.",
    CAPACITY: "capacity" =>
        "There are more current acts than `present.capacity` allows, so the epoch cannot be written with all of them.",
    POLICY: "policy" =>
        "The present wall is greater than `present.policy`, so the epoch cannot be written.",
    SAFETY: "safety" =>
        "The standing of somebody with a current act is below the wall or cannot be shown to reach it, so the epoch cannot be \
         written.",
    DOOR: "door" =>
        "The mean standing over the current acts is too low or cannot be shown to suffice, so the epoch cannot be written.",
    BRANCH: "branch" =>
        "Even the highest precision leaves open which rule sets the next price, so the epoch ends without one.",
    SELECTION: "selection" =>
        "Even the highest precision leaves open which point of the grid is the nearest, so the epoch ends without a next price.",
    NEXT_POLICY: "next policy" =>
        "The next wall would exceed the policy for the next epoch, so announce a higher one, or there is no next price.",

    /// The evidence in the record.
    RUNG: "rung" =>
        "The record tries another strength here than `standing_rules.rungs` has at this position, so it proves nothing.",
    SUPPORT: "support" =>
        "The bounds in the record do not contain what Check calculates, so the record is wrong.",
    EXACT: "exact" =>
        "The record claims exact standings where this release needs bounds for each person, so it can neither confirm nor refute \
         the record.",
    HULL: "hull" =>
        "The standing proposed for this person lies outside the range that the facts allow, so the record is wrong.",
    CERTIFICATE: "certificate" =>
        "The bound for the strength that the record selects is greater than one, so the record does not prove its standings.",

    /// The end of a budget, and mistakes of the library.
    LIMIT: "limit" =>
        "The next step costs more than is left of the limit that the fault names, so raise this limit and ask again.",
    PRECISION: "precision" =>
        "Even the highest precision of this release leaves this question open, so larger limits do not help.",
    U64_OVERFLOW: "u64 overflow" =>
        "The charges of this call exceed the largest 64-bit number, so the input is too large for one call.",
    ROW_POSITION: "row position" =>
        "A list has more rows than a position can count, so the input is too large for one call.",
    TEXT_LENGTH: "text length" =>
        "A calculated number has more digits than the call can count, so use numbers with fewer digits.",
    IDENTITY: "identity" =>
        "The library contradicts itself here, which is no mistake in your facts, so please report it.",
    BACKEND_REFUSAL: "backend refusal" =>
        "The arithmetic library refused or was interrupted, so ask again and report it if that does not help.",
    NONZERO_DIVISOR: "nonzero divisor" =>
        "A calculation would divide by zero, which earlier tests should have prevented, so please report it.",
    HOLD: "hold" =>
        "The library should have kept the present wall and did not, which is no mistake in your facts, so please report it.",
    CAP: "cap" =>
        "The library moved the wall further than a cap allows, which is no mistake in your facts, so please report it.",

    /// Where there is nothing to compare.
    NO_AUTHORS: "no authors" =>
        "Nobody takes part in this epoch, so there is nothing to compare here.",
    NO_ACTS: "no acts" =>
        "There are no current acts to test, so there is nothing to compare here.",
}
