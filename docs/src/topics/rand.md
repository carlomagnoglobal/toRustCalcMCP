# Random numbers

```text
  rand([[min,] beyond])       additive generator; randbit([n]), srand([seed])
  random([[min,] beyond])     Blum-Blum-Shub, slow; randombit([n]), srandom([...])

  > old = srandom(0); print random(1000), random(1000)
  510 899
  > print israndom(srandom()), randombit(8) < 256
  1 1

random gives calc's own numbers. For calc's rand numbers after srand(0) or
srand(n), the digits of a RAND book are needed, which cannot be part of this port:
name a file that has them, or calc's source file zrand.c, in RCALC_RAND_DIGITS.
srand of a matrix or list of 100 numbers matches calc without it. Otherwise rand
uses a generator of this port's own.

Neither is meant for secrets.
```
