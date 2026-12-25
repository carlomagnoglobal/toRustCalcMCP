# Expressions

```text
Constants:

  > print 0x1f, 0b101, 017, 1.5e3
  31 5 15 1500
  > print "text", 3+4i
  text 3+4i

A leading 0 means octal. a, b works out both and gives b; print shows each.

Strings are in single or double quotes, with \n, \t, \" and \x41 as in C, and
two next to each other join.

Conditions: 0, null, "" and what holds only zeros are false, the rest true.

  > print 5 > 3, !5, 5 > 3 ? "yes" : "no"
  1 0 yes

Assignments are expressions, and the operators can be combined with them:

  > (y = 5) + 1
  6
  > y *= 4; y
  20
  > print y++, ++y
  20 22

&& and || stop as soon as the result is known, and return the deciding value.
```
