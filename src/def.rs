use ecow::{EcoString, EcoVec};
use std::collections::HashMap;

//extern crate logos;
use logos::{Lexer, Logos, Skip};

// use chumsky::prelude::*;

/// a seabun token; contains all necessary information
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,    // what it is
    pub literal: EcoString, // raw form
    pub pos: CodePos,       // exact position
}

/// a position in code as: CodePos(LINE, COLUMN)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CodePos(pub usize, pub usize);

/*
    PRIORITATS:
    0. comentaris
    1. símbols
    2. literals
    3. paraules clau
    4. IDs i tipus
*/

/// the types of token that exist
/// anything not defined here is marked as a TokenKind::Error
#[derive(Logos, Clone, Debug, PartialEq, Eq)]
#[logos(extras=(usize, usize))]
#[logos(skip (r#"\s+?"#, |l| {
    for c in l.slice().chars() {
        if c == '\n' {
            l.extras.0 += 1;
            l.extras.1 = l.span().end;
        }
    }
    Skip
}))]
#[repr(u8)]
pub enum TokenKind {
    /* SYMBOL-BASED TOKENS */
    
    #[regex(r";[^\x00-\x1F]*", priority = 110)]
    Comment, // ; a line comment
    
    #[regex(r";;[^\x00-\x1F]+?", priority = 120)]
    Doc, // ;; doc comment
    
    #[regex("[.]", priority = 100)]
    ExprEnd, // end of an expression
    
    #[regex(",", priority = 100)]
    Comma, // separates expressions
    
    #[regex(",,", priority = 100)]
    DblComma, // like Rust's ..
    
    #[regex(",,=", priority = 100)]
    DblCommaEq, // like Rust's ..=
    
    #[regex("=", priority = 100)]
    Equal, // usu. used for bindings
    
    #[regex(":", priority = 100)]
    Colon, // separates fun or function name from parameter/argument list
    
    #[regex("!", priority = 100)]
    Bang, // ends parameter/argument list
    
    #[regex("[(]", priority = 100)]
    LParen, // nested expr start
    
    #[regex("[)]", priority = 100)]
    RParen, // nested expr end
    
    #[regex(r"\[", priority = 100)]
    LBracket, // array start
    
    #[regex(r"\]", priority = 100)]
    RBracket, // array end
    
    #[regex("[{]", priority = 100)]
    LBrace, // block start
    
    #[regex("[}]", priority = 100)]
    RBrace, // block end
    
    #[regex("[{][{]", priority = 101)]
    LDblBrace, // tuple literal start
    
    #[regex("[}][}]", priority = 101)]
    RDblBrace, // tuple literal end
    
    #[regex("[+]", priority = 100)]
    Plus,
    
    #[regex("-", priority = 100)]
    Minus,
    
    #[regex("[*]", priority = 100)]
    Star, // multiplication (x*y)
    
    #[regex("/", priority = 100)]
    Slash, // division (x/y)
    
    #[regex(r"\^", priority = 100)]
    Caret, // power (x^y)
    
    #[regex("%", priority = 100)]
    Percent, // remainder, aka C's modulo (x%y)
    
    #[regex("#", priority = 100)]
    Hash, // type-casts like "as"
    
    #[regex("@", priority = 100)]
    AtSign, // like C "*T"; pointer type (@T) or "value at address" (bc it's read "at" lololol)
    
    #[regex("~", priority = 100)]
    Tilde, // "address of"; a tilde because & is bitwise "and"
    
    #[regex("->", priority = 100)]
    Arrow, // will denote return type for funs and mabe smth more??
    
    #[regex("¬", priority = 100)]
    NotSign, // ¬a
    
    #[regex("&", priority = 100)]
    And, // a & b
    
    #[regex("~&", priority = 100)]
    BitAnd, // a ~& b
    
    // support for ¦ and ~¦ because i want :PPP
    #[regex(r"\||¦", priority = 100)]
    Or, // a | b, a ¦ b
    
    #[regex(r"~\||~¦", priority = 100)]
    BitOr, // a ~| b, a ~¦ b
    
    #[regex(r"\\", priority = 100)]
    Xor, // a \ b

    #[regex(r"~\\", priority = 100)]
    BitXor, // a ~\ b
    
    /* LETTER-BASED TOKENS */
    
    #[regex("show", priority = 60)]
    Show, // print an array of chr-compatible elements to screen (no newline)
    
    #[regex("read", priority = 60)]
    Read, // read a str from stdin
    
    #[regex("as", priority = 60)]
    As, // type casting
    
    #[regex("let", priority = 60)]
    Let, // immutable binding declaration
    
    #[regex("mut", priority = 60)]
    Mut, // mutable binding declaration
    
    #[regex("def", priority = 60)]
    Def, // unique type definition
    
    #[regex("alias", priority = 60)]
    Alias, // non-unique type definition
    
    #[regex("fun", priority = 60)]
    Fun, // function literal; fun: parameter type, ... -> type
    
    #[regex("give|back", priority = 60)]
    Return,
    
    #[regex("rec", priority = 60)]
    Rec, // record literal; rec: field type, ...!
    
    #[regex("if", priority = 60)]
    If, // if _ (in|is _) _ (else _)
    
    #[regex("when", priority = 60)]
    When, // when (_) (in|is) _ -> _, ...(, else _) ; AKA switch/match
    
    #[regex("else", priority = 60)]
    Else,
    
    #[regex("loop", priority = 60)]
    Loop, // rust-style infinite loop
    
    #[regex("while", priority = 60)]
    While, // while _ _
    
    #[regex("for", priority = 60)]
    For, // for _ in _ _
    
    #[regex("is", priority = 60)]
    Is, // x is num, x is bln
    
    #[regex("in", priority = 60)]
    In, // x in [1, 2, 3], x in 1,,4
    
    #[regex("do", priority = 60)]
    Do, // single-expression code block, for convenience
    
    #[regex("get", priority=60)]
    Get, // planned module import keyword
    
    /* LITERAL-BASED TOKENS */
    
    #[regex("nil", priority = 40)]
    Nil, // null value/type
    
    #[regex(r"\d+", priority = 40)]
    Num, // 1, 2, 3, 4; can be narrowed down to any num, unum, or chr type
    
    #[regex(r"[\d]+d[\d]*", priority = 40)]
    Dot, // 1d5, 0d103, -9d9; no "d.." because it'd be a type id
    
    #[regex(
        r#"("")|(")([^"\\\x00-\x1F]|\\(["\\bnfrt]|u[a-fA-F0-9]{4}|x[a-fA-F0-9]{2}))+?(")"#,
        priority = 40
    )]
    Str, // "hola", "HOLA", "HoLa123", "\""
    
    #[regex(r#"(<<>>)|(<<)([^\x00-\x1F]|\\>)+?(>>)"#, priority = 40)]
    RawStr, // <<hola>>, <<HOLA>>, <<it's "fine"!>>, <<only escape is\>>> (only escape is >)
    // i hope the quirky (raw) string doesn't get interpreted as a separate string inside a normal string hwlp-
    // (or viceversa lmao)
    
    // ONE character or escape
    #[regex(
        r#"('')|(')([^'\\\x00-\x1F]|\\(['\\bnfrt]|u[a-fA-F0-9]{4}|x[a-fA-F0-9]{2}))(')"#,
        priority = 40
    )]
    Chr, // 'c', '\u6F', '\\', '\'', '\n'
    
    #[regex("true|false|yes|no", priority = 40)]
    Bln, //  ^^these
    
    // these can refer to both type names and identifiers
    // you can guess correctly based on the context, of course:
        // Word Word => 100% identifier then type
        // Word = ... => 100% identifier
        // fun: Word Word -> Word  => 100% identifier, type, and type
        // Word Word Word => error!!
    // this is because identifiers can't go after another identifier
    #[regex(r#"[\w][\w\d]*"#, priority = 20)]
    Word, // foo, bar_, _baz, bar2, seabun
    
    /// a parsing error OR an unknown token
    Error,
}

/// every possible Seabun expression
#[allow(unused)]
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    // ----- SIMPLE EXPRESSIONS -----
    // these consist of a single non-self-referential value (aka plain values and that's it)
    
    /// empty expression; throws an error in declarations
    Empty,
    
    /// zero-size value
    Nil,
    
    /// signed integer
    Num(i128),
    
    /// unsigned integer
    UNum(u128),
    
    /// float
    Dot(f64),
    
    /// string literal
    Str(EcoString),
    
    /// character literal
    Chr(u32),
    
    /// boolean
    Bln(bool),
    
    /// variable/function/type name
    Name(EcoString),
    
    
    // ----- SIMPLE COMPOUND EXPRESSIONS -----
    // they produce a concrete value and kind
    
    /// tuple literal. e.g: {{1, 2}}, {{'a', 62, }}
    Tup(EcoVec<Expr>),
    
    /// array
    Arr(EcoVec<Expr>, VarKind), // this varkind is the first value's kind
    
    /// record literal. e.g: rec: x num!
    Rec(HashMap<EcoString, (Expr, VarKind)>), // TODO: figure out if this would work
    
    /// field/element access literal. e.g: a#b, a[1], a{{1}} (or a#1)
    Access {
        from: Box<Expr>, // name, array,
        get: Box<Expr>,
    },
    
    /// function literal. e.g: fun: arg num do ..., fun -> chr do ..., fun: arg num -> chr do ...
    Fun {
        kind: VarKind,                              // return type
        args: (usize, HashMap<EcoString, VarKind>), // argument types + names
        body: Box<Expr>,
    },
    
    /// arithmetic operation
    MatOp {
        // x+y, x-y, x*y, x/y, x^x, x%x
        left: Box<Expr>,
        right: Box<Expr>,
        op: char,
    },

    /// logic ooperation
    LogOp {
        // x&y, x|y, x\y, ¬x
        left: Box<Expr>,
        right: Box<Expr>,
        op: char,
    },
    
    /// bitwise operations
    BitOp {
        // x~&y, x~|y, x~\y, ~¬x
        // the char is the second one, so '&' for "~&", '|' for "~|", etc.
        left: Box<Expr>,
        right: Box<Expr>,
        op: char,
    },
    
    // ----- COMPLEX COMPOUND EXPRESSIONS -----
    // they produce an Expr::Empty value and a VarType::Unknown kind (tl;dr: can't be values)
    
    /// code blocks may or may not produce a value
    Block(EcoVec<Expr>),
    
    /// represents a new push to the stack, allocation on the heap, or type definition
    Bind {
        // e.g. let s = "". -> Bind {id: "s".into(), kind: (BindKind::Value, VarKind::Str), val: Box::new(Expr::Str("a".into()))}
        id: EcoString,
        kind: (BindKind, VarKind),
        val: Box<Expr>,
    },
    
    /// represents a change to an already existing mutable binding
    ReBind {
        // e.g. a = 2. -> ReBind {id: "a".into(), val: Box::new(Expr::Num(2))}
        id: EcoString,
        val: Box<Expr>,
    },
}

/*
#[derive(Clone, Debug, PartialEq)]
#[repr(u8)]
pub enum OpKind {
    
}
*/

/// every possible variable kind in seabun;
/// these enum fields only contain the bare minimum in type info
#[derive(Clone, Debug, PartialEq)]
#[repr(u8)]
pub enum VarKind {
    Nil,        // similar to Rust's unit or C's void
    Num(NBit),  // default = isize
    Unum(NBit), // default = isize
    Dot(NBit),  // default = like fsize; T32 to T128
    Str(NBit),  // default = like [u8]; up to T32
    Chr(NBit),  // default = u8; up to T32
    Bln(NBit),  // default = b8
    
    Ptr(Box<VarKind>), // pointer to a type
    Array {
        kind: Box<VarKind>,
        size: usize, // number of elements of the array
    },
    Slice(Box<VarKind>),
    Tuple(EcoVec<VarKind>),
    
    // records may only differ in property names.
    // as they are part of the type itself, it's easy to compare them and cast them
    Rec(HashMap<EcoString, VarKind>),
    /*
        an example would be:
            def rec_a rec:
                foo str,
                bar num!.
            def rec_b rec:
                foo str,
                bar num!.
            
            let something_a rec rec_a. ; rec rec_a: "", 0
            let something_b rec rec_b. ; rec rec_b: "", 0
            show (something_a == something_b) as str. ; false
            show (something_a == something_b as rec_a) as str. ; true
    */
    // same principle for functions.
    // as the arguments and return type are part of the type, you can cast them
    Fun {
        takes: EcoVec<VarKind>,
        returns: Box<VarKind>,
    },
    
    // custom unique type
    Custom(EcoString), // any is a custom type
    
    // resolves in the AST's second pass; if not, throws error
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum NBit {
    T8,
    T16,
    T32,
    T64,
    T128,
    TSize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BindKind {
    Immutable,
    Mutable,
    Define { unique: bool },
}

/// converts lex's captures to "Token"s
pub fn tokenize(lex: &mut Lexer<TokenKind>) -> EcoVec<Token> {
    lex.clone()
        .spanned() // gives (kind, span)
        .map(|el| {
            // el = one (kind, span) pair
            lex.next(); // advance lexer to get the slices

            //println!("token:\n{}\n----------", lex.slice()); // visualize current slice

            Token {
                kind: el.0.unwrap_or(TokenKind::Error), // if it can't be unwrapped it's an ERROR!!

                literal: lex.slice().trim().into(), // literal

                pos: {
                    // line and column
                    let line = lex.extras.0 + 1;
                    let column = lex.span().start - lex.extras.1;
                    CodePos(line, column)
                },
            }
        })
        .filter(|el| el.kind != TokenKind::Comment)
        .collect()
}


impl Expr {
    #[inline]
    pub fn empty(&self) -> bool {
        *self == Self::Empty
    }
    
    // URGENT: finish implementing merge function, it's critical
    pub fn merge(self, other: Self, errpos: CodePos) -> Option<Self> {
        unimplemented!();
        
        if other.empty() { return None; }
        
        return match self {
            Self::Block(exprs) => {
                exprs.push(other);
                Some(Self::Block(exprs))
            }
            
            Self::Tup(exprs) => {
                exprs.push(other);
                Some(Self::Tup(exprs))
            }
            
            Self::Arr(exprs, kind) => {
                // TODO: should check kind. how? idfk.
                exprs.push(other);
                Some(Self::Arr(exprs, kind))
            }
            
            _ => unimplemented!(),
        };
    }
    
    // TODO: implement function that detect's an expression's VarKind
    // ooooor check if the generated Expr-s are OK in a "second pass" AST check function
    // (^^^ not implemented for Expr obviously)
}

impl std::fmt::Display for CodePos {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}:{}", self.0, self.1)?;
        Ok(())
    }
}

#[allow(unused)]
#[macro_export]
macro_rules! get_t {
    ($from:expr) => {
        EcoString::from(std::any::type_name_of_val($from))
    };
    
    ($($from:expr),+) => {
        {
            let origin = [$($from),+];
            let mut res = EcoVec::<EcoString>::with_capacity(origin.len());
            for val in origin.iter() {
                res.push(std::any::type_name_of_val(val).into());
            }
            res
        }
    };
}

/*
// TODO: GET RID OF THIS AAAAAAAAAAAAAAAAAAAAAAAAAAAAH
/// array holding all types of token that throw an error when a
/// literal precedes them (e.g. 1 + 1 => "1" is the prefix of "+")
/// (dirty ass solution but imo easy to use, sorry for your eyes :P)
#[allow(unused)]
pub const NO_VAL_PREFIX: [TokenKind; 9] = [
    TokenKind::LParen,
    TokenKind::LBracket,
    TokenKind::LDblBrace,
    TokenKind::Num,
    TokenKind::Dot,
    TokenKind::Chr,
    TokenKind::Str,
    TokenKind::Fun,
    TokenKind::Word,
];
*/

