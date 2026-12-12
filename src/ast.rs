use std::ops::Range;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn range(self) -> Range<usize> {
        self.start..self.end
    }

    /// Map a byte offset in `source` to a 1-based (line, column) pair.
    /// Column counts Unicode scalar values since the last newline.
    pub fn line_col(self, source: &str) -> (usize, usize) {
        let offset = self.start.min(source.len());
        let mut line = 1usize;
        let mut col = 1usize;
        for ch in source[..offset].chars() {
            if ch == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
        }
        (line, col)
    }

    /// Exact user-facing diagnostic: `[ArrowLang Error at Line X, Col Y]: <msg>`.
    pub fn format_error(self, source: &str, message: &str) -> String {
        let (line, col) = self.line_col(source);
        format!("[ArrowLang Error at Line {line}, Col {col}]: {message}")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FunctionKind {
    Function,
    System,
    Kernel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecialItemKind {
    Mob,
    Chunk,
    Sim,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeKind {
    Struct,
    Enum,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribute {
    pub name: String,
    pub arguments: Option<String>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct EnumVariant {
    pub name: String,
    /// Payload type spellings (e.g. `["f64"]`), one per constructor argument.
    pub payload_tys: Vec<String>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct StructField {
    pub name: String,
    pub ty: String,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct TypeDecl {
    pub kind: TypeKind,
    pub name: String,
    pub visibility: Option<String>,
    pub attributes: Vec<Attribute>,
    /// Raw inner source between the braces .
    pub body: String,
    /// enum variants in declaration order (tag = index).
    pub variants: Vec<EnumVariant>,
    /// struct fields in declaration order.
    pub fields: Vec<StructField>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct HwReg {
    pub name: String,
    pub address: String,
    pub ty: String,
    pub public: bool,
    pub attributes: Vec<Attribute>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct TensorDecl {
    pub name: String,
    pub dims: Vec<usize>,
    pub elem: String,
    pub public: bool,
    pub attributes: Vec<Attribute>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct SpecialItem {
    pub kind: SpecialItemKind,
    pub public: bool,
    pub name: String,
    pub keyword_span: Span,
    pub body: String,
    pub body_span: Span,
    pub attributes: Vec<Attribute>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct Parameter {
    pub text: String,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct Function {
    pub kind: FunctionKind,
    pub public: bool,
    pub name: String,
    pub name_span: Span,
    pub generic_params: Option<String>,
    pub parameters: Vec<Parameter>,
    pub return_type: Option<String>,
    pub body: String,
    pub body_span: Span,
    pub attributes: Vec<Attribute>,
    pub span: Span,
}

#[derive(Clone, Debug, Default)]
pub struct Program {
    pub functions: Vec<Function>,
    pub types: Vec<TypeDecl>,
    pub special_items: Vec<SpecialItem>,
    pub hw_regs: Vec<HwReg>,
    pub tensors: Vec<TensorDecl>,
}
