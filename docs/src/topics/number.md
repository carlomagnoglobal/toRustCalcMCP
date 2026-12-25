# Numbers

```text
A number is an exact fraction of any size.

  > 2^127 - 1
  170141183460469231731687303715884105727
  > 1/3 + 1/6
  0.5
  > 0.1 + 0.2 == 0.3
  1
  > print num(-6/8), den(-6/8)
  -3 4

Functions with irrational results take the error allowed as a last argument,
and use epsilon() without it, 1e-20 to begin with. The result is a multiple of
it.

  > sqrt(2, 1e-5)
  1.41421
  > pi(1e-30)
  ~3.14159265358979323846

How many places are shown is separate:

  > display(30); pi(1e-30)
  20
  3.14159265358979323846264338328

Complex numbers use i after a number:

  > print (3 + 4i) * 2i, abs(3 + 4i), conj(3 + 4i)
  -8+6i 5 3-4i
  > sqrt(-4)
  2i

See also: rhelp config, for the output modes and rounding.
```
