# Errors

```text
A builtin that fails gives an error value, which can be kept and tested:

  > e = 1/0; print iserror(e), errsym(e)
  10001 E_DIVBYZERO
  > x = sqrt("a"); print errsym(x), iserror(x)
  E_SQRT_1 10024
  > iserror(5)
  0

Shown or used without being stored, such a failure is reported as an error, and
over MCP it always is.

  > mine = newerror("too tall"); y = error(mine); strerror(y)
  "too tall"

  errno()       the last system error
  error(n)      an error value for a number, name or symbol
  errcount(n)   how many there have been, or set the count
  errmax(n)     how many are allowed before the run stops; -1 is no limit
  stoponerror(n)

An error in a statement ends the run, or at a prompt just the line. With -c the
run goes on.
```
