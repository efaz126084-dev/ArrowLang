//! Pluggable radix/hardware abstraction. ArrowLang SSA IR is lowered through
//! a `BackendEmitter` selected by `--radix`, so `.arw` source never changes.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RadixArchitecture {
    BinaryBase2,
    BalancedTernaryBase3,
    CustomRadix(u8),
}

impl RadixArchitecture {
    pub fn from_cli(s: &str) -> Result<Self, String> {
        match s.trim() {
            "2" | "binary" | "base2" => Ok(Self::BinaryBase2),
            "3" | "ternary" | "balanced-ternary" | "base3" => Ok(Self::BalancedTernaryBase3),
            other => other
                .strip_prefix("custom:")
                .or_else(|| other.strip_prefix("radix:"))
                .and_then(|n| n.parse::<u8>().ok())
                .filter(|n| *n >= 2)
                .map(Self::CustomRadix)
                .ok_or_else(|| format!("invalid radix '{s}' (expected 2, 3, or custom:N)")),
        }
    }
    pub fn radix(self) -> u8 {
        match self {
            Self::BinaryBase2 => 2,
            Self::BalancedTernaryBase3 => 3,
            Self::CustomRadix(n) => n,
        }
    }
    pub fn is_ternary(self) -> bool {
        matches!(self, Self::BalancedTernaryBase3)
    }
}

/// Trait every native backend implements; swap radix without touching `.arw`.
pub trait BackendEmitter: Send + Sync {
    fn radix(&self) -> RadixArchitecture;
    /// Lower an integer constant to the backend digit representation.
    /// Binary/custom: plain two's-complement value. Ternary: balanced trits.
    fn lower_const(&self, v: i64) -> Vec<i64> {
        match self.radix() {
            RadixArchitecture::BalancedTernaryBase3 => encode_balanced_ternary(v)
                .iter()
                .map(|t| t.0 as i64)
                .collect(),
            _ => vec![v],
        }
    }
    /// Ternary dot products are multiplication-free (add/sub of accumulators).
    fn uses_multiplication_free_dot(&self) -> bool {
        self.radix().is_ternary()
    }
    fn name(&self) -> &'static str {
        match self.radix() {
            RadixArchitecture::BinaryBase2 => "binary",
            RadixArchitecture::BalancedTernaryBase3 => "balanced-ternary",
            RadixArchitecture::CustomRadix(_) => "custom-radix",
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RadixEmitter(pub RadixArchitecture);

impl Default for RadixArchitecture {
    fn default() -> Self {
        Self::BinaryBase2
    }
}
impl BackendEmitter for RadixEmitter {
    fn radix(&self) -> RadixArchitecture {
        self.0
    }
}

pub fn emitter_for(r: RadixArchitecture) -> Box<dyn BackendEmitter> {
    Box::new(RadixEmitter(r))
}

impl std::fmt::Display for RadixArchitecture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BinaryBase2 => f.write_str("binary-base2"),
            Self::BalancedTernaryBase3 => f.write_str("balanced-ternary-base3"),
            Self::CustomRadix(n) => write!(f, "custom-radix-{n}"),
        }
    }
}

/// Trit: -1, 0, or +1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Trit(pub i8);

impl Trit {
    pub const NEG: Self = Self(-1);
    pub const ZERO: Self = Self(0);
    pub const POS: Self = Self(1);
    pub fn clamp(v: i64) -> Self {
        Self(v.clamp(-1, 1) as i8)
    }
    pub fn neg(self) -> Self {
        Self(-self.0)
    }
    pub fn add(self, o: Self) -> (Self, Self) {
        // multiplication-free ternary addition with carry
        match (self.0, o.0) {
            (1, 1) => (Self::NEG, Self::POS),
            (-1, -1) => (Self::POS, Self::NEG),
            _ => (Self(self.0 + o.0), Self::ZERO),
        }
    }
    pub fn mul(self, o: Self) -> Self {
        Self(self.0 * o.0)
    }
}

/// Tryte: 5 trits, values in -(3^5-1)/2..=(3^5-1)/2 = -121..=121.
pub type Tryte = [Trit; 5];

pub fn encode_balanced_ternary(mut v: i64) -> Vec<Trit> {
    if v == 0 {
        return vec![Trit::ZERO];
    }
    let mut out = Vec::new();
    while v != 0 {
        let r = v.rem_euclid(3);
        // balanced digit: 0->0, 1->+1, 2->-1 with carry
        let (d, carry) = match r {
            1 => (Trit::POS, 0),
            2 => (Trit::NEG, 1),
            _ => (Trit::ZERO, 0),
        };
        out.push(d);
        v = v.div_euclid(3) + carry;
    }
    out
}

pub fn decode_balanced_ternary(trits: &[Trit]) -> i64 {
    trits.iter().rev().fold(0i64, |acc, t| acc * 3 + t.0 as i64)
}

/// Multiplication-free ternary dot product over trit vectors.
pub fn ternary_dot(a: &[Trit], b: &[Trit]) -> i64 {
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| x.mul(*y).0 as i64)
        .sum()
}
