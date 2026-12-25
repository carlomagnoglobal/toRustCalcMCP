# Operators

```text
From the tightest binding to the loosest. Those of one line group to the left,
except ^, the prefix operators and the assignments.

  ++  --  after or before a variable
  [ ]  [[ ]]  .  ( )
  ! after a number       factorial
  ^  **                  power
  +  -  !  ~  \  #  /  before a value; & address of, * what it points to
  *  /  //  %  \         times, divided by, integer quotient, remainder, setminus
  +  -
  #                      difference: the size of a - b, or what bits differ by
  &
  ~                      exclusive or
  |
  <<  >>  ^^
  ==  !=  <  <=  >  >=
  &&
  ||
  ? :
  =  += -= *= /= %= //= &= |= ^= <<= >>= **= ~= \= #=
  ,

  > print -7^2, 2^3^2, 2^-1
  -49 512 0.5
  > print 7 / 2, 7 // 2, 7 % 2, -7 % 2
  3.5 3 1 -1
  > print 6 & 3, 6 | 3, 6 ~ 3, 6 \ 3, 1 << 10
  2 7 5 4 1024
  > print 7 # 9, #6, /4
  2 2 0.25

Strings:

  > "ab" + "cd"
  "abcd"
  > "ab" * 3
  "ababab"
  > -"abc"
  "cba"

Operators also work on complex numbers, on matrices of the same shape, on each
element of a list for % and //, and on objects with functions for them.
```
