use std::collections::HashMap;
use ternary_grammar::*;

#[test]
fn broken_input_is_an_error() {
    for bad in [
        "(1 + 1", "((x)", "1 >", "(1 > 0)", "(seq 10)", "(seq 0x)", "(seq)", "(if 1 0",
    ] {
        assert!(Parser::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn very_deep_input_is_an_error_not_a_crash() {
    for open in ["(", "neg "] {
        assert!(Parser::parse(&open.repeat(200_000)).is_err());
    }
}

#[test]
fn an_operator_in_the_wrong_place_is_an_error() {
    let one = || Box::new(TernaryExpr::Literal(Trit::Pos));
    let vars = HashMap::new();
    assert!(Evaluator::eval(&TernaryExpr::Unary(Op::Add, one()), &vars).is_err());
    assert!(Evaluator::eval(&TernaryExpr::Binary(Op::Negate, one(), one()), &vars).is_err());
    assert!(Evaluator::eval(&TernaryExpr::Seq(Vec::new()), &vars).is_err());
}
