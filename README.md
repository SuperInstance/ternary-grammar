# ternary-grammar: Context-free grammar and parser for ternary strategy expressions

A recursive-descent parser, AST, evaluator, and generator for expressions built from ternary values (−1, 0, +1) and strategy operators (add, multiply, max, min, negate, compose).

## Why This Exists

Ternary strategies get complex fast. "If signal A is positive, then negate signal B, otherwise take the max of B and C" is painful to express as nested function calls. This crate gives you a text-based expression language with a proper grammar, parser, and evaluator so you can define, serialize, and reason about strategy logic without writing Rust for every variant.

## Core Concepts

- **Trit** — A single ternary value: `Neg` (−1), `Zero` (0), or `Pos` (+1). Analogous to a bit, but three states instead of two.
- **TernaryExpr** — An AST node representing a strategy expression. Can be a literal trit, a variable reference, a unary/binary operation, a conditional, or a sequence.
- **Op** — A strategy operator: `Add` (clamped sum), `Multiply` (clamped product), `Max`, `Min`, `Negate`, `Compose` (sequential, right-biased).
- **Clamped arithmetic** — Ternary addition and multiplication produce results in {−1, 0, +1} by clamping. For example, 1 + 1 = 1 (not 2).
- **Grammar** — A context-free grammar (CFG) defining the legal forms of ternary expressions. Uses production rules like `expr → literal | variable | unary | binary | conditional | sequence`.
- **Tokenizer** — Converts expression text into a stream of tokens: literals (`-1`, `0`, `1`), operators (`+`, `*`, `>>`), keywords (`if`, `seq`, `neg`, `max`, `min`), variables, and parentheses.

## Quick Start

```toml
# Cargo.toml
[dependencies]
ternary-grammar = "0.1"
```

```rust
use ternary_grammar::*;
use std::collections::HashMap;

// Parse an expression from text
let expr = Parser::parse("(1 + -1)").unwrap();
assert_eq!(expr, TernaryExpr::Binary(
    Op::Add,
    Box::new(TernaryExpr::Literal(Trit::Pos)),
    Box::new(TernaryExpr::Literal(Trit::Neg)),
));

// Evaluate with variable bindings
let expr = Parser::parse("(x * y)").unwrap();
let mut vars = HashMap::new();
vars.insert("x".to_string(), Trit::Pos);
vars.insert("y".to_string(), Trit::Neg);
let result = Evaluator::eval(&expr, &vars).unwrap();
assert_eq!(result, Trit::Neg); // 1 * -1 = -1

// Simplify constant sub-expressions
let expr = Parser::parse("((1 + -1) * 0)").unwrap();
let simplified = Evaluator::simplify(&expr);
assert_eq!(simplified, TernaryExpr::Literal(Trit::Zero));
```

## API Overview

| Type / Function | What it is |
|---|---|
| `Trit` | Ternary value: `Neg`, `Zero`, `Pos` |
| `Op` | Operator: `Add`, `Multiply`, `Max`, `Min`, `Negate`, `Compose` |
| `TernaryExpr` | AST node: `Literal`, `Var`, `Unary`, `Binary`, `If`, `Seq` |
| `Grammar` | CFG definition with production rules and terminals |
| `Tokenizer::tokenize` | Converts expression text to a token stream |
| `Parser::parse` | Parses text into a `TernaryExpr` AST |
| `Generator` | Generates random-ish expressions up to a given depth |
| `Evaluator::eval` | Evaluates an expression given variable bindings |
| `Evaluator::simplify` | Constant-folds sub-expressions |

## How It Works

**Parsing pipeline.** Text goes through `Tokenizer::tokenize` which produces a flat list of `Token` values. Then `Parser` runs a recursive-descent parse over those tokens, building a `TernaryExpr` AST. Parenthesized expressions are handled explicitly: `(` triggers `parse_inner` which looks for keywords (`if`, `seq`) or binary operators.

**Evaluation.** `Evaluator::eval` walks the AST recursively. Binary operations use clamped arithmetic—results stay in {−1, 0, +1}. The `Compose` operator is right-biased: it returns the right operand's value. Conditionals branch on whether the guard evaluates to `Pos` (truthy) or anything else (falsy).

**Simplification.** `Evaluator::simplify` performs constant folding: if both operands of a binary expression are literals, it evaluates them and replaces the sub-expression with the result. This runs bottom-up through the AST.

**Generation.** `Generator` produces expressions by walking down from a maximum depth, choosing among literal, variable, unary, and binary forms using a deterministic counter (not truly random—useful for reproducible test cases).

**Grammar.** The `Grammar` struct encodes the production rules. It's introspectable: you can query terminals, non-terminals, and production alternatives. The grammar does not drive parsing directly (the parser is hand-written), but serves as a reference definition and can be used for documentation or validation.

## Known Limitations

- **No operator precedence.** All binary operators have the same precedence; use parentheses to disambiguate. `1 + 0 * -1` without parens will parse left-to-right, which may not be what you intend.
- **Generator is deterministic, not random.** The `Generator` uses a wrapping counter, not a proper RNG. It's meant for producing varied test expressions, not for cryptographic or statistical use.
- **`relabel` transform is a no-op.** `TransformStage::relabel` exists as a placeholder but cannot capture the suffix string because stages use function pointers (`fn`), not closures. Use `TransformStage::new` with a custom function instead.
- **Variables must be pre-bound.** There is no late binding, environment model, or free-variable analysis. If you evaluate an expression referencing a variable not in the `HashMap`, you get an error.

## Use Cases

- **Configuration-driven strategies.** Let users write `"(-1 >> x)"` in a config file and parse it at startup. Change strategies without recompiling.
- **Strategy serialization.** Use `format!("{}", expr)` to serialize a strategy expression, then `Parser::parse` to reconstruct it. Wire-format for inter-process communication.
- **Test case generation.** Use `Generator` to produce diverse strategy expressions for property-based testing of downstream crates.

## Ecosystem Context

Downstream of `ternary-search` (search might produce expressions). Used by `ternary-pipeline` (pipeline stages can embed parsed expressions). No direct dependency on other ternary crates—this is a language-level tool.

## License

MIT

## See Also
- **ternary-compiler** — related
- **ternary-language** — related
- **ternary-language-evolution** — related
- **ternary-regex** — related
- **ternary-codes** — related

