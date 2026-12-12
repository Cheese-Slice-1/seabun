use crate::aster::helper::errors::*;
use crate::def::{CodePos, Expr, NBit, Token, TokenKind, VarKind};

use ecow::{EcoString, EcoVec, eco_vec};
use unescaper::unescape;

// URGENT: migrate to non-recursive asap
/// precedence-based non-composite expression parser
pub fn parse_val(value: EcoVec<Token>, errpos: CodePos) -> (usize, Expr) {
    if value.is_empty() {
        return (0, Expr::Empty);
    }

    /*
    // single token expression
    // URGENT: remove in favor of purely loop-based parsing
    if value.len() == 1 {
        return match &value[0] {
            // kind (Expr) isn't Cow (clone-on-write)

            // a variable/type/etc. name
            Token {
                kind: TokenKind::Word,
                literal,
                ..
            } => (1, Expr::Name(literal.clone())),

            // a integer
            Token {
                kind: TokenKind::Num,
                literal,
                pos,
            } => (1, Expr::Num(
                literal
                    .parse::<i128>()
                    .unwrap_or_else(|_| malformed("num literal", *pos)),
            )),

            // a float
            Token {
                kind: TokenKind::Dot,
                literal,
                pos,
            } => (1, Expr::Dot(
                literal
                    .replace("d", ".")
                    .parse::<f64>()
                    .unwrap_or_else(|_| malformed("dot literal", *pos)),
            )),

            // a boolean
            Token {
                kind: TokenKind::Bln,
                literal,
                pos,
            } => (1, Expr::Bln(match &literal[..] {
                "yes" | "true" => true,
                "no" | "false" => false,
                _ => malformed("bln literal", *pos),
            })),

            // a character literal
            Token {
                kind: TokenKind::Chr,
                literal,
                pos,
            } => {
                let raw: char = unescape(literal.get(1..literal.len() - 1).unwrap_or(r"\u0000"))
                    .unwrap_or_else(|_| malformed("chr literal", *pos))
                    .chars()
                    .next()
                    .unwrap_or('\x00');

                (1, Expr::Chr(raw as u32))
            }

            // do NOT try collapse them into one
            // it'll bring destruction to the compiler, and headaches to me
            Token {
                kind: TokenKind::Str,
                literal,
                pos,
            } => {
                let unescaped = unescape(
                    &unbun_str(TokenKind::Str, literal, *pos)[..]) // dumbass everything
                        .unwrap_or_else(|_| {
                            dumbass_compiler(TokenKind::Str, literal)
                        }
				);

                println!("{unescaped}");

                (1, Expr::Str(unescaped.into()))
            }
            Token {
                kind: TokenKind::RawStr,
                literal,
                pos,
            } => {
                let unescaped = unescape(
					&unbun_str(TokenKind::RawStr, literal, *pos)[..]) // dumbass everything
						.unwrap_or_else(|_| {
							dumbass_compiler(TokenKind::RawStr, literal)
						}
				);

                println!("{unescaped}");

                (1, Expr::Str(unescaped.into()))
            }

            Token {
                kind: TokenKind::RParen,
                ..
            } => malformed("expression (no opening parentheses)", errpos),

            _ => malformed("or unimplemented expression", errpos),
        };
    }
    */

    let mut current_expr = Expr::Empty;
    let mut expr_stack = EcoVec::<Expr>::new();
    let mut level: isize = 0;

    // NOTE: the idea is to make "res" recover with merges (like, an operation + value = operation with one operand)
    // instead of the previous recursive calls. that way it also makes it easier to parse sub-values withput worrying
    // about matching closing delimiters :3 (i think??)
    // TODO: adapt single token branches from above but here and for variable token number.
    let mut length: usize = 0; // length in tokens of the value
    while length < value.len() {
        match &value[length] {
            Token {
                kind: TokenKind::Error,
                literal,
                pos,
            } => unknown(literal, *pos),
            
            // a parenthesized expression
            Token {
                kind: TokenKind::LParen,
                pos,
                ..
            } => {
                if !current_expr.empty() {
                    expr_stack.push(current_expr.clone());
                    current_expr = Expr::Empty;
                }
                
                level += 1;
            }
            
            Token {
                kind: TokenKind::LBrace,
                pos,
                ..
            } => {
                unimp(*pos);
            }

            Token {
                kind: TokenKind::RParen,
                pos,
                ..
            } => {
                unimp(*pos);
                
                if expr_stack.len() < 1 {
                    malformed("parenthesized expression", *pos);
                }

                let previous = expr_stack.pop()
                    .unwrap_or_else(|| {
                        eprintln!("None on expr_stack after checking, wtf?");
                        std::process::exit(3)
                    });
            }

            Token {
                kind: TokenKind::Word,
                literal,
                ..
            } => current_expr = Expr::Name(literal.clone()),

            Token {
                kind: TokenKind::Num,
                literal,
                pos,
            } => {
                let num = Expr::Num(
                    literal
                        .parse::<i128>()
                        .unwrap_or_else(|_| malformed("num literal", *pos)),
                );
                
                let last = if !current_expr.empty() {
                    current_expr.clone()
                } else {
                    expr_stack.pop().unwrap_or_else(|| Expr::Empty)
                };
                
                match last {
                    Expr::Empty // first expression being parsed
                    => {
                        current_expr = num;
                    }
                    
                    Expr::MatOp {left, right, op } if !left.empty() && right.empty()
                    => current_expr = Expr::MatOp {
                        left: left,
                        right: Box::new(num),
                        op: op,
                    },
                    
                    Expr::LogOp { left, right, op } if !left.empty() && right.empty()
                    => current_expr = Expr::LogOp {
                        left: left,
                        right: Box::new(num),
                        op: op,
                    },
                    
                    Expr::BitOp { left, right, op } if !left.empty() && right.empty()
                    => current_expr = Expr::BitOp {
                        left: left,
                        right: Box::new(num),
                        op: op,
                    },
                    
                    Expr::Access { from, get } if !from.empty() && get.empty()
                    => current_expr = Expr::Access {
                        from: from,
                        get: Box::new(num),
                    },
                    
                    _ => {
                        println!("single.rs:239-240");
                        unimp(*pos)
                    },
                }
            }

            Token {
                kind: TokenKind::ExprEnd,
                pos,
                ..
            } => {
                // URGENT: make it work with non-recursive approach.
                //println!("expr_stack.len(): {}\nlevel: {}\ncurrent_expr: {:?}\nexpr_stack: {:?}\n", expr_stack.len(), level, current_expr, expr_stack);
                if expr_stack.len() < 1 && level < 1 {
                    //stop_here("single.rs:250", "testing parse_val")
                    break;
                } else {
                    unimp(errpos);
                }
            }

            _ => malformed("expression (probably missing a delimeter)", value[0].pos),
        }

        length += 1;
    }

    /*
        ideas:
            - parse tokens as if they were characters
            - no operator precedence; pure LtR, only parenthesized expressions have precedence
            - LParen => increase expr_stack.len()
            - RParen => decrease expr_stack.len(). return when 0, error if less
    */
    
    //unimp(errpos);
    
    if expr_stack.len() < 1 && !current_expr.empty() {
        return (length, current_expr);
    } else {
        panic!("what the hell man");
    }
}

pub fn to_varkind(toks: EcoVec<Token>, errpos: CodePos) -> VarKind {
    // predefined literals
    //if toks.len() <= 1 {
    //    let Some(tok) = toks.first() else {
    //        return VarKind::Unknown;
    //    };
    //    
    //    return match &tok.literal[..] {
    //        "nil" => VarKind::Nil,
    //        "num" => VarKind::Num(NBit::TSize),
    //        "unum" => VarKind::Unum(NBit::TSize),
    //        "dot" => VarKind::Dot(NBit::TSize),
    //        "chr" => VarKind::Chr(NBit::T8),
    //        "str" => VarKind::Str(NBit::T8),
    //        "bln" => VarKind::Bln(NBit::T8),
    //        _ => VarKind::Custom(tok.literal.clone()), // non-primitive (custom/alias)
    //    };
    //}

    // TODO: implement complex types like funs, recs, arrays, etc.
    // very important so remember eh?

    let mut detected_t = VarKind::Unknown;
    let mut level: usize = 0; // how deep are we?

    // FIXME: "make it loop goddamnit!! you dumb slice of cheese!!!" - you, probably
    for (i, tok) in toks.iter().enumerate() {
        //println!("{i}.1) {tok:#?}");
        
        match tok {
            Token {
                kind: TokenKind::ExprEnd,
                pos,
                ..
            } => if level < 1 {
                return detected_t;
            } else {
                unimp(*pos);
            }
            
            Token { kind: TokenKind::Nil, .. } => detected_t = VarKind::Nil,
            
            Token {
                kind: TokenKind::Word,
                literal,
                ..
            } => {
                detected_t = match &literal[..] {
                    "num" => VarKind::Num(NBit::T32),
                    "unum" => VarKind::Unum(NBit::T32),
                    "dot" => VarKind::Dot(NBit::T32),
                    "chr" => VarKind::Chr(NBit::T8),
                    "str" => VarKind::Str(NBit::T8),
                    "bln" => VarKind::Bln(NBit::T8),
                    _ => VarKind::Custom(tok.literal.clone()), // non-primitive (custom/alias)
                };
            }
            
            Token {
                kind: TokenKind::LDblBrace,
                pos,
                ..
            } => {
                match detected_t {
                    VarKind::Unknown => detected_t = VarKind::Tuple(eco_vec![]),
                    VarKind::Ptr(kind) if *kind == VarKind::Unknown => detected_t = VarKind::Ptr(Box::new(VarKind::Tuple(eco_vec![]))),
                    _ => unimp(*pos),
                }
                
                level += 1;
            },
            
            Token {
                kind: TokenKind::RDblBrace,
                pos,
                ..
            } => unimp(*pos),
            
            Token {
                kind: TokenKind::Fun,
                pos,
                ..
            } => unimp(*pos),
            
            _ => unimp(errpos),
        }
        
        println!("\"{}\" changes detected_t to {:?}", tok.literal, detected_t);
    }

    //unimp(errpos)
    detected_t
}

#[inline]
pub fn unbun_str(kind: TokenKind, string: &EcoString, pos: CodePos) -> EcoString {
    match kind {
        TokenKind::Str => {
            let end = string.len() - 1;
            string
                .get(1..end)
                .unwrap_or_else(|| malformed("string literal", pos))
                .into()
        }
        TokenKind::RawStr => {
            let end = string.len() - 2;
            string
                .get(2..end)
                .unwrap_or_else(|| malformed("raw string literal", pos))
                .into()
        }
        _ => dumbass_compiler(kind, string),
    }
}

