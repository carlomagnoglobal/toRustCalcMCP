# Random numbers

```text
  rand([[min,] beyond])       additive generator; randbit([n]), srand([seed])
  random([[min,] beyond])     Blum-Blum-Shub, slow; randombit([n]), srandom([...])

  > old = srandom(0); print random(1000), random(1000)
  510 899
  > print israndom(srandom()), randombit(8) < 256
  1 1

Both give calc's own numbers, from the start and after any seed. rand is quick;
random is slow. rand also takes its table from a matrix or list of 100 numbers:
srand(m). As in calc, what srand(n) gives also depends on how many numbers were
taken before it; seed(n), this port's own, always gives the same, and seeds
randint and randperm too.

Neither is meant for secrets.
```
