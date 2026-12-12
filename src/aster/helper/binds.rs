use crate::aster::helper::{
    errors::{malformed, unimp},
    single::{parse_val, to_varkind},
};
use crate::def::{BindKind, Expr, NBit, Token, TokenKind, VarKind};

use ecow::{EcoString, EcoVec};

/// parses a binding.
/// takes two parameters:
/// - "tokens": the vector of tokens that conform the bind (not including the Dot token)
/// - "bind_kind": the chosen bind type
pub fn parse_bind(tokens: EcoVec<Token>, bind_kind: BindKind) -> (usize, Expr) { // usize = length of the code chunk
    use crate::get_t;
    // line and column of malformed/unknown token
    let errpos = tokens.first().unwrap_or_else(|| panic!("this shouldn't happen")).pos;

    // "parts" are the declaration's sides
    let parts = tokens
        .get(1..tokens.len())
        .unwrap_or_else(|| malformed("declaration", errpos))
        .splitn(2, |tok| tok.kind == TokenKind::Equal)
        .collect::<EcoVec<_>>();
    
    
    // return Expr::Empty;
    
    // if there's nothing between let/mut/def and "=", SCREAAAM "malformed declaration"
    if parts
        .first()
        .unwrap_or_else(|| malformed("declaration", errpos))
        .is_empty()
    {
        malformed("declaration", errpos);
    }
    
    // name = variable/type name
    // var_kind = 
    let (name, var_kind, rest) = (
        parts
            .first() // parts[0] contains both name and type
            .unwrap_or_else(|| malformed("declaration (missing name and type)", errpos))
            .first(), // variable name; obligatory
        parts
            .first()
            .unwrap_or_else(|| malformed("declaration (missing name and type)", errpos))
            .get(1..), // variable type
        parts
            .get(1) // variable value
            .cloned(),
    );

    let holds = match var_kind {
        Some(toks) => to_varkind(EcoVec::from(toks), errpos),
        _ => match bind_kind {
            BindKind::Define { .. } => malformed("declaration (def/alias need a type)", errpos),
            _ => VarKind::Unknown,
        }
    };

    let (length, value) = match rest {
        Some(toks) => parse_val(
            toks.into(),
            errpos,
        ),
        _ => match bind_kind {
            BindKind::Define { .. } => (0, Expr::Empty),
            _ => malformed("declaration", errpos),
        },
    };

    //println!("name: {:#?}\nholds: {:#?}\nvalue: {:#?}\nlength: {:?}\n", &name, &holds, &value, &length);
    //crate::aster::helper::errors::stop_here("binds.rs:68", "testing parse_bind");

    (
        length,
        Expr::Bind {
            id: name.unwrap().literal.clone(),
            kind: (bind_kind, holds),
            val: Box::new(value),
        },
    )
}

pub fn parse_rebind(tokens: EcoVec<Token>) -> Expr {
    unimp(tokens.first().unwrap_or_else(|| unimp(crate::def::CodePos(0, 0))).pos)
}

