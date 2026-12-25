# Introduction

```text
rcalc is a Rust port of calc, the arbitrary-precision calculator by David I.
Bell and Landon Curt Noll. It runs calc's language and adds functions of its
own. Integers and fractions are exact; only irrational results are rounded, to
within epsilon.

  > 2^100
  1267650600228229401496703205376
  > 1/3 * 3
  1
  > sqrt(2)
  1.4142135623730950488
  > x = 6; x * 7
  42

An assignment prints nothing. A dot is the last value shown:

  > 12 * 12
  144
  > . + 1
  145

A number that had to be cut short is printed with a leading ~:

  > 2/3
  ~0.66666666666666666667

Leave with quit, exit or Ctrl-D.

help TOPIC and help NAME show calc's own help; help rcalc lists this port's
topics, such as this one. show builtin lists every builtin. Start with: help
rcalc/usage, help rcalc/statement, help rcalc/operator.
```
