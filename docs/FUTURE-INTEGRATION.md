# Future Integration: ternary-grammar

## Current State
Context-free grammar for ternary strategy expressions with `Grammar` (CFG + production rules), `TernaryExpr` AST (Literal/Var/Unary/Binary/If/Seq), `Parser` (recursive descent), `Generator` (expression generation from grammar), and `Evaluator`. Operators: Add, Multiply, Max, Min, Negate, Compose.

## Integration Opportunities

### With Protocol Parsing
`Parser` becomes the frontend for `ternary-protocol`'s message parsing. Messages are ternary expressions: "if (avoided) then suppress else signal" maps directly to `TernaryExpr::If`. `Grammar` production rules define valid protocol messages. Invalid messages fail parsing, providing natural protocol validation without a separate schema.

### With ternary-compiler (Strategy DSL)
`Parser` feeds `ternary-compiler`'s pipeline. Instead of compiling raw strategy text, users write strategy expressions using the grammar: `max(avoid(x), choose(y)) >> neg(z)`. `TernaryExpr` AST converts to `StrategyIR`. This gives the compiler a proper DSL instead of ad-hoc text parsing.

### With ternary-spreadsheet (Formula Language)
`FormulaEngine` in ternary-spreadsheet evaluates `TernaryExpr` formulas. Users write cell formulas using the grammar's syntax: `= max(A1, B1) + C1`. The `Evaluator` computes results. This gives the spreadsheet a typed, ternary-aware formula language instead of generic arithmetic.

## Potential in Mature Systems
The grammar becomes the universal expression language for the ternary ecosystem. Room configuration is a ternary expression. Agent policies are ternary expressions. Inter-room communication is ternary expression exchange. The grammar ensures everything is type-safe (only ternary operations) and compositional (expressions compose via `Seq` and `Compose`).

## Cross-Pollination Ideas
- `Generator` could use `ternary-fitness` to generate high-fitness strategy expressions
- `TernaryExpr::If` conditionals connect to `ternary-compiler-optimizer`'s `JumpIfNeg/Zero/Pos` — the grammar AST maps 1:1 to VM opcodes
- `Grammar` production rules could be validated against `ternary-science`'s strategy species — only generate grammatically valid species
- `Evaluator` could run within `ternary-consensus` `VotingRound` — each node evaluates the same expression on its local state

## Dependencies for Next Steps
- Integration with ternary-compiler's StrategyIR for the compilation pipeline
- Error reporting with source location tracking for user-facing DSL errors
- Grammar extension for room-specific expressions (door predicates, agent queries)
- Connection to ternary-spreadsheet's FormulaEngine
