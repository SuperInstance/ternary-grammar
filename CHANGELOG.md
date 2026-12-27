# Changelog

## 0.2.0

- A missing `)`, a lone `>`, run-together digits and an empty `seq` are errors. Before, they were accepted.
- Deeply nested input is an error instead of a stack overflow (limit 128). Generator depth is capped at 16.
- `eval` returns an error for an operator used with the wrong number of operands.
