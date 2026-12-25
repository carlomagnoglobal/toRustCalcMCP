# Settings

```text
config(name) reads a setting. config(name, value) changes it and returns the old
value. config("all") is everything; giving that back restores it.

  > print config("display"), config("epsilon")
  20 0.00000000000000000001
  > old = config("mode", "frac"); 0.75
  3/4
  > old = config("mode", "hex"); 255
  0xff
  > old = config("mode", "real"); 0.75
  0.75

  mode        fraction integer real scientific exponential hexadecimal octal
              binary, engineering
  display     decimal places shown
  epsilon     the error allowed in irrational results
  tilde       whether ~ marks a number that was cut short
  leadzero    0.5 or .5
  fullzero    pad with zeros to the full number of places
  quo, mod, round, appr, cfappr, cfsim, sqrt, outround, triground
              how each rounds: 0 down, 1 up, 2 toward zero, 3 away from zero,
              16 to 19 the same at a half only, 24 a half to even
  maxprint    how many elements a list or a matrix shows
  tab         start result lines with a tab, at a prompt
  prompt, more
              the prompts

Short forms: display(n), epsilon(x) and base(n), which sets the output mode.

  > print round(2.5, 0, 24), round(2.5, 0, 1)
  2 3
  > round(1234.567, 2, 32 + 24)
  1200

Adding 32 to a rounding mode counts significant figures instead of places.
```
