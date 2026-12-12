//! Private numerical verification carriers from the selected consumer source.
//! (´dec:pnprep:carriers´)
//! (´tab:pnprep:carriers´) (´def:pnprep:inclusion´)
use crate::evidence::primitive::PrimitiveRecord;

/// Exact reference source parameters: rate = intercept + slope times the defining wall.
/// This verification carrier does not replace a frozen charged price.
/// (´[PEERNETWORK-alg:design:residual]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationSource {
    pub name: String,
    pub count: String,
    pub intercept: String,
    pub slope: String,
}

/// A positive off-diagonal base score is the square root of this exact radicand.
/// (´[PEERNETWORK-alg:design:transport]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationEdge {
    pub source: String,
    pub target: String,
    pub radicand: String,
}

/// Separately declared full-emission verification map; all lists retain their input order.
/// The wall is a checked defining enclosure supplied by the owning composition.
/// (´[PEERNETWORK-alg:design:residual]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationInput {
    pub sources: Vec<VerificationSource>,
    pub edges: Vec<VerificationEdge>,
    pub wall: crate::evidence::primitive::Range,
    pub shape: Vec<String>,
    pub depth_mass: Vec<String>,
    pub retention: String,
    pub strength: String,
    pub endpoint_bits: u32,
}

/// Independently reconstructed box map with its scalar evidence and charged composition.
/// (´[PEERNETWORK-alg:design:residual]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoxMapRecord {
    pub input: VerificationInput,
    pub coordinates: Vec<crate::evidence::primitive::Range>,
    pub image: Vec<crate::evidence::primitive::Range>,
    pub hull: Vec<crate::evidence::primitive::Range>,
    pub inner_hull: Vec<crate::evidence::primitive::Range>,
    pub singleton: Vec<bool>,
    pub support: Vec<Vec<usize>>,
    pub fence: crate::evidence::primitive::Range,
    pub contraction: String,
    pub primitives: Vec<PrimitiveRecord>,
    pub work: u64,
}

/// Image-first residual bound around the exact y=F(z), with a distinct one-map comparison.
/// (´[PEERNETWORK-alg:design:residual]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwoMapRecord {
    pub first: BoxMapRecord,
    pub second: BoxMapRecord,
    pub one_map_radius: String,
    pub radius: String,
    pub enclosure: Vec<crate::evidence::primitive::Range>,
    pub assembly_work: u64,
}

/// Inflation and a separate measured allowance for a corroborating local check.
/// (´[PEERNETWORK-alg:design:residual]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalDeclaration {
    pub inflation: String,
    pub padding: String,
    pub maximum_work: u64,
}

/// A local inclusion never replaces the global residual certificate.
/// (´[PEERNETWORK-alg:design:residual]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocalVerdict {
    Included,
    Unresolved,
}

/// Reconstructible interval forward derivatives and the rational Krawczyk image.
/// The preconditioner is the declared identity, with denominator one.
/// (´[PEERNETWORK-alg:design:residual]´)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalRecord {
    pub declaration: LocalDeclaration,
    pub active: Vec<usize>,
    pub center: Vec<crate::evidence::primitive::Range>,
    pub domain: Vec<crate::evidence::primitive::Range>,
    pub preconditioner: Vec<Vec<String>>,
    pub preconditioner_denominator: String,
    pub jacobian: Vec<Vec<crate::evidence::primitive::Range>>,
    pub asserted: Vec<crate::evidence::primitive::Range>,
    pub jacobian_norm: String,
    pub inflation_radius: String,
    pub image_radius: String,
    pub above_wall: bool,
    pub verdict: LocalVerdict,
    pub primitives: Vec<PrimitiveRecord>,
    pub work: u64,
}
