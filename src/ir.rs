//! ArrowLang SSA IR: blocks of instructions over named values (explicit dests).

use std::collections::BTreeMap;

pub type ValId = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PointeeTy {
    I8,
    I32,
    I64,
    F32,
    F64,
    Int { bits: u8, signed: bool },
}

impl PointeeTy {
    pub fn ty(self) -> Ty {
        match self {
            Self::I8 => Ty::I8,
            Self::I32 => Ty::I32,
            Self::I64 => Ty::I64,
            Self::F32 => Ty::F32,
            Self::F64 => Ty::F64,
            Self::Int { bits, signed } => Ty::Int { bits, signed },
        }
    }

    pub fn from_ty(ty: Ty) -> Option<Self> {
        Some(match ty {
            Ty::I8 => Self::I8,
            Ty::I32 => Self::I32,
            Ty::I64 => Self::I64,
            Ty::F32 => Self::F32,
            Ty::F64 => Self::F64,
            Ty::Int { bits, signed } => Self::Int { bits, signed },
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ty {
    I1,
    I8,
    I32,
    I64,
    F32,
    F64,
    F32x4,
    F32x8,
    Int { bits: u8, signed: bool },
    Pointer { pointee: PointeeTy, mutable: bool },
    Str,
}

impl Ty {
    pub fn is_float(self) -> bool {
        matches!(self, Self::F32 | Self::F64 | Self::F32x4 | Self::F32x8)
    }

    pub fn is_simd(self) -> bool {
        matches!(self, Self::F32x4 | Self::F32x8)
    }

    pub fn pointee(self) -> Option<Self> {
        match self {
            Self::Pointer { pointee, .. } => Some(pointee.ty()),
            _ => None,
        }
    }

    pub fn is_mutable_pointer(self) -> bool {
        matches!(self, Self::Pointer { mutable: true, .. })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    DivS,
    DivU,
    RemS,
    RemU,
    And,
    Or,
    Xor,
    Shl,
    ShrS,
    ShrU,
    Eq,
    Ne,
    LtS,
    LtU,
    LeS,
    LeU,
    GtS,
    GtU,
    GeS,
    GeU,
    FEq,
    FNe,
    FLt,
    FLe,
    FGt,
    FGe,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Const {
    Int(i64),
    Float(f64),
    Bool(bool),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Inst {
    Const {
        dest: ValId,
        ty: Ty,
        value: Const,
    },
    BinOp {
        dest: ValId,
        op: BinOp,
        ty: Ty,
        lhs: ValId,
        rhs: ValId,
    },
    Load {
        dest: ValId,
        ty: Ty,
        addr: ValId,
    },
    Store {
        ty: Ty,
        addr: ValId,
        value: ValId,
    },
    Call {
        dest: Option<ValId>,
        func: String,
        args: Vec<ValId>,
        ret_ty: Option<Ty>,
    },
    /// multi-value call (flattened enum return: tag + payload values).
    CallMulti {
        dests: Vec<ValId>,
        func: String,
        args: Vec<ValId>,
        ret_tys: Vec<Ty>,
    },
    Print {
        value: ValId,
    },
    Select {
        dest: ValId,
        ty: Ty,
        cond: ValId,
        a: ValId,
        b: ValId,
    },
    /// Width/sign conversion (sextend/ireduce/fpromote/fdemote/fcvt).
    Cast {
        dest: ValId,
        ty: Ty,
        from_ty: Ty,
        value: ValId,
    },
    /// bit-preserving reinterpret (float payload <-> i64 carrier slot).
    Bitcast {
        dest: ValId,
        ty: Ty,
        from_ty: Ty,
        value: ValId,
    },
    Splat {
        dest: ValId,
        ty: Ty,
        value: ValId,
    },
    Fma {
        dest: ValId,
        ty: Ty,
        a: ValId,
        b: ValId,
        c: ValId,
    },
    HorizontalSum {
        dest: ValId,
        vector: ValId,
    },
    StrConst {
        dest: ValId,
        value: String,
    },
    /// Plain value copy (`dest = value`). Slot writes and CSE merges use
    /// this instead of an identity addition (`value + 0`), so backends emit
    /// a register move (or nothing) rather than an add.
    Copy {
        dest: ValId,
        ty: Ty,
        value: ValId,
    },
    /// High half of the `bits`-wide product `lhs * rhs`. Used by the
    /// optimizer to replace constant division/remainder with a
    /// multiply-high and a shift, which avoids the hardware divide.
    MulHi {
        dest: ValId,
        ty: Ty,
        signed: bool,
        lhs: ValId,
        rhs: ValId,
    },
}

#[derive(Clone, Debug, Default)]
pub struct Block {
    pub label: String,
    pub insts: Vec<Inst>,
    pub terminator: Terminator,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Terminator {
    Ret(Option<ValId>),
    /// multi-value return for flattened enum returns.
    RetMulti(Vec<ValId>),
    Jump(String),
    Branch {
        cond: ValId,
        then_: String,
        else_: String,
    },
    Unreachable,
}

impl Default for Terminator {
    fn default() -> Self {
        Terminator::Unreachable
    }
}

#[derive(Clone, Debug)]
pub struct Function {
    pub name: String,
    pub params: Vec<(String, Ty)>,
    /// param value ids, parallel to `params`
    pub param_vals: Vec<ValId>,
    pub ret_ty: Option<Ty>,
    /// when set, the function returns multiple values (flattened enum:
    /// tag first, then payloads). `ret_ty` then holds the tag type.
    pub ret_tys: Vec<Ty>,
    pub blocks: Vec<Block>,
    pub values: BTreeMap<ValId, Ty>,
    pub next_val: ValId,
}

#[derive(Clone, Debug, Default)]
pub struct Module {
    pub name: String,
    pub functions: Vec<Function>,
}

impl Function {
    pub fn new(name: String, params: Vec<(String, Ty)>, ret_ty: Option<Ty>) -> Self {
        let mut values = BTreeMap::new();
        let mut param_vals = Vec::new();
        for (_, t) in &params {
            let v = param_vals.len() as ValId;
            values.insert(v, *t);
            param_vals.push(v);
        }
        Self {
            name,
            params,
            param_vals: param_vals.clone(),
            ret_ty,
            ret_tys: Vec::new(),
            blocks: vec![Block {
                label: "entry".into(),
                ..Default::default()
            }],
            values,
            next_val: param_vals.len() as ValId,
        }
    }
    pub fn fresh(&mut self, ty: Ty) -> ValId {
        let v = self.next_val;
        self.next_val += 1;
        self.values.insert(v, ty);
        v
    }
    pub fn inst_count(&self) -> usize {
        self.blocks.iter().map(|b| b.insts.len()).sum()
    }
}
