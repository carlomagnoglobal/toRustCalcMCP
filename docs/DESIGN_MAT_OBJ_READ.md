# Design: `mat`, `obj` and `read`

Status: implemented (`src/matrix.rs`, `src/eval.rs`). The open questions were
decided as: `--mcp` allows `read`; matrix builtins still accept lists of lists;
negative indices stay for lists, not matrices. Reference: `calc help mat`, `calc help obj`,
`calc help read`.

## What is missing underneath

Assignment takes only a name (`Expr::Assign(String, _)`), and `a[i]` can be read
but not written. `mat` and `obj` both need assignment to a *place*, so that comes
first.

## Stage 1: places

- A `Place` is a variable name plus a path of steps: `Index(Vec<i64>)` (`a[1,2]`),
  `Flat(i64)` (`a[[5]]`) and `Field(String)` (`p.x`).
- `Expr::Assign` takes a place expression. Compound assignment and `++`/`--`
  evaluate the indices once, then read and write through the same place.
- Lexer: `[[`, `]]` and `.` for member access. A lone `.` stays "last result";
  a member access is `.` directly after a name, `]` or `)`.
- `a[b[0]]` must still lex, so the parser, not the lexer, pairs `[[`.

## Stage 2: `read`

The smallest of the three, and it unblocks the upstream files that load others.

- `read [-once] file` is a statement. The name is a bare word or a string; `.cal`
  is added when missing.
- Lookup order: the directory of the file being read, then the working directory,
  then `CALCPATH`.
- `Interp` keeps the canonical paths already read, for `-once`, and a depth limit
  against cycles.
- The MCP server can already open files with `fopen`, so this adds no new access,
  but it does run what it reads. Decide whether `--mcp` should refuse it.

## Stage 3: `mat`

- `Value::Matrix { bounds: Vec<(i64, i64)>, data: Vec<Value> }`, up to 4
  dimensions, stored in index order as `calc` does.
- Syntax: `mat a b[3]`, `a = mat[2,3]`, `mat a[2:5] = {1,,3}`, `local mat`.
- Value semantics: assignment copies, as `calc` does.
- `+ - * / ^`, unary minus, `==`, printing, and element-wise builtins.
- Move `det`, `inverse`, `mattrans`, `matdim`, `matsum` and the rest from lists of
  lists to matrices. **Breaking:** decide whether they keep accepting lists.

## Stage 4: `obj`

- `obj name {a, b}` registers a type in `Interp`; `obj name x, y` creates zeroed
  values: `Value::Object { kind: Rc<ObjType>, fields: Vec<Value> }`.
- An operator or builtin with an object argument calls `name_add`, `name_mul`,
  `name_print`, `name_cmp` and so on when defined. One dispatch function, used by
  `eval_binary`, `eval_unary`, `call` and rendering.
- `isobj`, `isobjtype`, `istype`.

## Order and size

| Stage | Depends on | Rough size | Upstream cases that mention it |
|-------|------------|------------|--------------------------------|
| places | - | medium; touches lexer, parser, eval | needed by 3 and 4 |
| `read` | - | small | some |
| `mat` | places | large | part of about 230 |
| `obj` | places | large | part of about 230 |

The case count is a count of failures whose message points at these features
(indexing, matrix variables, `set()`). Some will fail for further reasons, so it
is an upper bound.

## Open questions

1. Should `--mcp` allow `read`?
2. Should the matrix builtins keep accepting lists of lists?
3. Should `a[i]` keep the port's negative indices? `calc` rejects them.
