<!-- Made by tests/reference.rs; do not edit. -->

# rcalc

arbitrary-precision calculator, a Rust port of calc

```text
rcalc [options] [--] [commands ...]
```

- [Description](#description)
- [Options](#options)
- [Commands](#commands)
- [Defining functions](#defining-functions)
- [Statements](#statements)
- [Expressions](#expressions)
- [Operators](#operators)
- [Variables](#variables)
- [Numbers](#numbers)
- [Settings](#settings)
- [Types](#types)
- [Lists](#lists)
- [Strings](#strings)
- [Matrices](#matrices)
- [Associations](#associations)
- [Objects](#objects)
- [Files](#files)
- [Blocks](#blocks)
- [Pointers](#pointers)
- [Errors](#errors)
- [Protect](#protect)
- [Show](#show)
- [Random numbers](#random-numbers)
- [Scripts](#scripts)
- [Interrupts](#interrupts)
- [Functions](#functions)
- [Environment](#environment)
- [Authors](#authors)

## Description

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

help NAME shows calc's own help. rhelp lists this port's topics, such as this
one, and rhelp NAME shows one, or a function in short. show builtin lists every
builtin. Start with: rhelp usage, rhelp statement, rhelp operator.
```

## Options

```text
  rcalc [options] [--] [commands ...]
  toRustCalcMCP --mcp

With commands, rcalc runs them and stops. Without, it reads standard input: at
a terminal it prompts and keeps a history.

  -c          go on after an error
  -C          allow custom()
  -d          no messages about resource files and libraries
  -D c:r:u    set the calc, resource and user debug levels
  -e          ignore CALCRC, CALCPATH and other settings in the environment
  -f file     run a file; it must be the last option, and what follows is
              left for argv() when -s is given
  -h          a short summary
  -i          read standard input after the commands
  -m 0..7     what is allowed: 4 reading, 2 writing, 1 running programs
  -m MODE     show numbers as real, frac, int, hex, oct, bin, sci or eng
  -O          start with calc's old settings
  -p          read commands from standard input, without a prompt
  -q          skip the startup files
  -s          the arguments are for argv(), not commands
  -u          accepted; output is never held back
  -v          the version

Examples:

  rcalc '2^256'
  rcalc -m frac '1/3 + 1/6'
  echo '3 * 4' | rcalc -p
  rcalc -q -f script.cal

An error ends the run, with exit status 1, unless -c is given.

See also: rhelp environment, rhelp command, rhelp mcp.
```

## Commands

### `help [name ...]`

calc's own help on a topic; $x stands for the name in the variable x

```text
> help abs
```

### `man [name ...]`

the same as help

```text
> man abs
```

### `? [name]`

the same as help, at the prompt only

```text
> ? abs
```

### `rhelp [name]`

this port's help on a topic, a command or a function; rhelp all shows everything

```text
> rhelp sin
```

### `show kind`

what the session holds; see rhelp show

```text
> define double(x) = 2*x
double(x) defined
> show functions
Name	Arguments
----	---------
double      	1

Number: 1
```

### `read [-once] file ...`

run calc scripts; -once skips one that has been read

```text
> f = fopen("half.cal", "w"); fputs(f, "define half(x) = x/2;\n"); fclose(f)
> read half.cal
half(x) defined
> half(10)
5
```

### `write file`

save the global variables and functions as a script

```text
> x = 5
> write saved.cal
> x = 0
> read saved.cal
> x
5
```

### `cd [directory]`

change directory, or go home

```text
> cd photos
```

### `! command`

run a command of the system, at the prompt only

```text
> ! date
```

### `quit ["text"]`

leave, or end the script or eval that is running; the text is printed first

```text
> quit "Goodbye"
```

### `exit ["text"]`

the same as quit

```text
> exit
```

### `abort ["text"]`

stop whatever is running and return to the prompt

```text
> abort "gave up"
```

### `print value, value : value`

print values; a comma leaves a space, a colon none, and a last one keeps the line open

```text
> print 1, 2 : 3, "four"
1 23 four
```

### `define name(a, b = value) = expression;  define name(a) { ... }`

make a function

```text
> define area(w, h = 2) = w * h
area(w,h) defined
> area(3)
6
> area(3, 5)
15
```

### `undefine name ... or undefine * or undefine static name`

remove functions, all of them, or a static name

```text
> define twice(x) = 2*x
twice(x) defined
> undefine twice
twice() undefined
> isdefined("twice")
0
```

### `return [value]`

leave a function with a value

```text
> define sign(x) { if (x < 0) return "minus"; return "plus"; }
sign(x) defined
> sign(-4)
"minus"
```

### `if (test) statement [else statement]`

choose

```text
> x = 5
> if (x > 3) print "big"; else print "small"
big
```

### `for (start; test; step) statement`

repeat with a counter

```text
> for (i = 1; i <= 3; i++) print i^2
1
4
9
```

### `while (test) statement`

repeat while the test is true

```text
> n = 3
> while (n > 0) print n--
3
2
1
```

### `do statement while (test)`

repeat, testing at the end

```text
> n = 3
> do print n--; while (n > 0)
3
2
1
```

### `break`

leave the loop or the switch

```text
> for (i = 1; i < 10; i++) { if (i == 3) break; print i; }
1
2
```

### `continue`

go on with the next round of the loop

```text
> for (i = 1; i < 5; i++) { if (i == 3) continue; print i; }
1
2
4
```

### `switch (value) { case a: ... default: ... }`

choose by value

```text
> x = 2
> switch (x) { case 1: print "one"; break; case 2: print "two"; break; default: print "many"; }
two
```

### `goto label`

go on at a label of the same function

```text
> define f(n) { again: print n; if (--n > 0) goto again; }
f(n) defined
> f(2)
2
1
```

### `global name [= value], ...`

declare global variables

```text
> global rate = 5, total
> print rate, total
5 0
```

### `local name [= value], ...`

declare variables of a function

```text
> define f(x) { local y = x + 1; return y * 2; }
f(x) defined
> f(4)
10
```

### `static name [= value], ...`

declare variables that a function or file keeps

```text
> define tick() { static n = 0; return ++n; }
tick() defined
> tick()
1
> tick()
2
```

### `mat name[size, ...] [= {values}]`

make a matrix

```text
> mat M[2,2] = {1, 2, 3, 4}
> M[1,0]
3
> M * M

mat [2,2] (4 elements, 4 nonzero):
  [0,0] = 7
  [0,1] = 10
  [1,0] = 15
  [1,1] = 22

```

### `obj type {elements};  obj type name [= {values}]`

declare a type of object, or make one

```text
> obj point {x, y}
> obj point P = {3, 4}
> P.x + P.y
7
```

## Defining functions

```text
A function is one expression, or statements in braces. A braced function returns
null unless it says return.

  > define square(x) = x^2
  square(x) defined
  > square(12)
  144
  > define fact2(n) { if (n <= 1) return 1; return n * fact2(n - 1); }
  fact2(n) defined
  > fact2(20)
  2432902008176640000

A variable must be declared to belong to the function; others are global.
static ones keep their value from call to call.

  > define next() { static count = 0; return ++count; }
  next() defined
  > print next(), next(), next()
  1 2 3

A parameter may have a default value, and a call may pass fewer arguments, which
are then null, or more, which param(n) reads; param(0) is how many there are.

  > define scaled(x, by = 10) = x * by
  scaled(x,by) defined
  > print scaled(3), scaled(3, 2)
  30 6
  > define total() { local i, s = 0; for (i = 1; i <= param(0); i++) s += param(i); return s; }
  total() defined
  > total(1, 2, 3, 4)
  10

Arguments are copies. A backquote passes the variable itself:

  > define twice(v) { v *= 2; }
  twice(v) defined
  > n = 21; twice(`n); n
  42

undefine removes a function, and undefine * all of them.
```

## Statements

```text
Statements end at a semicolon or, outside all brackets, at the end of the line.
Keep the body of an if or a loop, or its opening brace, on the same line.

  { ... }                          a group
  if (test) ... else ...
  while (test) ...
  do ... while (test)
  for (first; test; step) ...
  switch (value) { case v: ... default: ... }
  break, continue, return [value]
  goto name                        name: marks the place
  print a, b                       a comma puts a space, a colon nothing
  local, global, static            declare variables
  mat, obj                         declare matrices and objects
  define, undefine                 functions
  quit, exit, abort                leave
  read, write, cd, help, show      see rhelp command

Examples:

  > for (i = 0; i < 5; i++) print i^2,; print "."
  0 1 4 9 16 .
  > i = 3; while (i) { print i:; i--; } print "!"
  321!
  > switch (2 + 1) { case 3: print "three"; break; default: print "other"; }
  three

print ends the line unless its list ends with a comma or a colon.

Comments are /* ... */, and ## up to the end of the line. A single # is an
operator; see rhelp operator.
```

## Expressions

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

## Operators

```text
From the tightest binding to the loosest. Those of one line group to the left,
except powers and shifts, which group to the right.

  ( )  [ ]  [[ ]]  .  ++  --  &x  *p    an element, a step, an address, a pointer
  x!                                    factorial
  ^  **  <<  >>                         power, shifts
  -  +  !  ~  \  #  /   before a value   minus, not, complement, 1 over
  &  ~  \                               and, exclusive or, and not
  |                                     or
  *  /  //  %                           times, divided by, quotient, remainder
  +  -  #                               a # b is the size of a - b
  ==  !=  <  <=  >  >=
  &&
  ||
  ? :
  =                                     from right to left
  +=  -=  *=  /=  //=  %=  ^=  **=  &=  |=  <<=  >>=
  ,                                     both, and the value of the last

So shifts and bit operators bind more tightly than in C: 1 + 1<<2 is 5. A sign at
the start of a sum belongs to the whole first term: -7 % 2 is -(7 % 2).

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

Null is nothing to + & and |, and makes most other results null. An error value
stays one. Operators also work on complex numbers, on matrices of the same shape,
on each element of a list for % and //, and on objects with functions for them.
```

## Variables

```text
A variable starts to exist when it is first given a value or declared.

  > x = 5; x
  5
  > isnull(null())
  1
  > a = b = 3; a + b
  6

Inside a function a name means a parameter, a declared local or static
variable, or a global one, in that order. Assigning to an undeclared name in a
function sets the global variable.

static at the top level of a file keeps a variable to that file.

Names may have letters, digits and underscores, and an extension: any length.

  show globals          the global variables and their values
  show statics          the static ones
  free(x, y)            set variables to zero and free what they held
  freeglobals()         the same for all of them
  protect(x, status)    guard a variable; see rhelp protect
```

## Numbers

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

## Settings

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

## Types

```text
  null, number, complex, string, list, matrix, association, object, file,
  block, octet of a block, pointer, config state, hash state, random state,
  error value

  > print typeof(2), typeof("a"), typeof(list())
  number string list
  > print isnum(2), isstr("a"), islist(list()), ismat(3), isint(1/2)
  1 1 1 0 0
  > print size("four"), size(list(1, 2, 3)), size(12345)
  4 3 1

There are tests isassoc, isblk, isconfig, iserror, isfile, ishash, isident,
isnull, isobj, isptr, israndstate, isrand, isreal and issimple too.

calc's own types are described under: rhelp number, string, list, mat, assoc,
obj, file, block, pointer, error.
```

## Lists

```text
  > x = list(10, 20, 30); x
  list (3 elements, 3 nonzero):
  	[[0]] = 10
  	[[1]] = 20
  	[[2]] = 30
  > print x[[0]], x[2], size(x)
  10 30 3
  > append(x, 40); push(x, 5); print x[0], x[4]
  5 40
  > print pop(x), remove(x), size(x)
  5 40 3

append and remove work at the end, push and pop at the start. insert and delete
work in the middle, and search finds a position:

  > insert(x, 1, 15); print x[1], search(x, 20), delete(x, 1), size(x)
  15 2 15 3

  head(x, n)  tail(x, n)  segment(x, from, to)
  join(x, y)  reverse(x)  sort(x)  makelist(n)
  select(x, "f")  count(x, "f")     elements for which f is true

  > print sum(sort(list(3, 1, 2))), avg(1, 2, 3, 6), max(4, 9, 2)
  6 3 9

Lists may hold any values, other lists included. This port also reads x[-1] as
the last element.
```

## Strings

```text
  > s = "hello"
  > print size(s), strlen(s), s[0], strcat(s, "!", "!")
  5 5 104 hello!!
  > print substr(s, 2, 3), strpos(s, "ll"), strtoupper(s)
  ell 3 HELLO

Positions in substr and strpos count from 1; s[i] counts from 0 and is one
character's number.

  > print str(1/4), eval("2 + 3"), strprintf("%d-%s-%x", 12, "ab", 255)
  0.25 5 12-ab-0xff
  > print char(65), ord("A")
  A 65
  > print strcmp("a", "b"), ("a" < "b"), ("ab" == "ab")
  -1 1 1

Operators: see rhelp operator. isalpha, isdigit, isspace and their relatives test
characters; strscan and strscanf take strings apart.

This port adds trim, split, replace, startswith, endswith, lpad and rpad:

  > print trim("  x  "), replace("hello", "l", "L")
  x heLLo
```

## Matrices

```text
  > mat A[2,2] = {1, 2, 3, 4}
  > print det(A), A[1,0], A[[3]]
  -2 3 4
  > A * A
  mat [2,2] (4 elements, 4 nonzero):
    [0,0] = 7
    [0,1] = 10
    [1,0] = 15
    [1,1] = 22
  > A^-1 * A == (mat[2,2] = {1, 0, 0, 1})
  1

There are up to four dimensions, and an index range may start anywhere:

  > mat v[-1:1] = {5, 6, 7}; print v[-1], matmin(v, 1), matmax(v, 1), size(v)
  5 -1 1 3

  matdim(m)  matmin(m, d)  matmax(m, d)    dimensions and index bounds
  matsum(m)  mattrace(m)  mattrans(m)  inverse(m)
  matfill(m, value [, diagonal])           fill a variable in place
  dp(v, w)  cp(v, w)                       dot and cross products

A matrix may hold any values, matrices included: m[2][3].
```

## Associations

```text
An association finds a value by one or more keys of any type.

  > a = assoc(); a["pi"] = 3; a[2, "x"] = "two"
  > print a["pi"], a[2, "x"], size(a), isnull(a["none"])
  3 two 2 1
  > a
    assoc (2 elements):
    ["pi"] = 3
    [2,"x"] = "two"

a[[n]] is the element at position n, in calc's own order, and indices(a, n) its
keys. delete(a, key) removes one, and search(a, value) finds a position.
```

## Objects

```text
An object type has named elements, and functions named after it say what
operators do.

  > obj point {x, y}
  > define point_add(a, b) { local obj point r; r.x = a.x + b.x; r.y = a.y + b.y; return r; }
  point_add(a,b) defined
  > define point_print(a) { print "(" : a.x : "," : a.y : ")" :; }
  point_print(a) defined
  > obj point p = {1, 2}; obj point q = {3, 4}
  > p + q
  (4,6)
  > s = p + q; print s.y
  6

Among the functions looked for are: _add _sub _neg _mul _div _mod _quo _pow _inv
_abs _norm _conj _scale _shift _round _int _frac _cmp _rel _test _sgn _print.
```

## Files

```text
  > f = fopen("/dev/null", "w"); print isfile(f), fputs(f, "text"), fclose(f)
  1  

  fopen(name, mode)       r w a, with + for both ways and b
  fclose(f ...)           close; without a file, all of them
  fgetline(f)             a line without its end; fgets keeps it
  fgetc fgetstr fgetfield fgetfile fscan fscanf
  fputs fputc fputstr fprintf fflush
  fseek(f, n [, whence])  ftell rewind fsize feof ferror ftruncate
  freopen(f, mode [, name])
  files(n)                the open files; 0 to 2 are the standard ones

A failure gives an error value; test it with iserror. This port adds exists,
isdir, mkdir, rename, remove(name), rm and cp for file names. -m on the command
line can forbid all of this.
```

## Blocks

```text
A block is a row of octets that can grow.

  > b = blk(8); b[0] = 255; b[1] = 65; print size(b), b[0], b[1]
  8 255 65
  > copy("xyz", b, 0, 3, 4); print char(b[4]), char(b[6])
  x z
  > n = blk("store", 4); n[2] = 7; blk("store")[2]
  7

  blk([name,] length, chunk)    a new block, or a named one
  copy(from, to, from_at, count, to_at)
  blkcpy(to, from, count, to_at, from_at)
  blkfree(b)  blocks([n])  sizeof(b)
  config("blkbase"), config("blkfmt"), config("blkverbose"), config("blkmaxprint")
                                how a block shows
```

## Pointers

```text
& gives the address of a variable, an element or an octet, and * follows it:

  > x = 5; p = &x; *p = 6; x
  6
  > mat m[3] = {1, 2, 3}; q = &m[1]; print *q, isptr(q)
  2 2

A pointer to an octet can be moved, and two of them subtracted or compared:

  > b = blk(4); b[2] = 9; r = &b[0]; print *(r + 2) == 9, &b[3] - r
  1 3

Other addresses take no arithmetic: that gives the error E_INVALID_ADDR_OP, as in
calc after version 2.15.1.
```

## Errors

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

## Protect

```text
protect(x, status) limits what may be done with a variable, matrix element or
the like, and protect(x) returns the status. The bits, added together:

     1  nothing may be assigned to it      16  nothing may be copied into it
     2  its value may not change           32  its size may not change
     4  its type may not change            64  it may not be assigned from
     8  no error value may be stored      128  nothing may be copied from it

  > x = 5; protect(x, 1); y = (x = 6); print x, protect(x)
  5 1
  > protect(x, 0); x = 7; x
  7

A negative status removes its bits, and a third argument reaches that many levels
of elements down.
```

## Show

```text
  show builtin        the builtin functions
  show function       the functions defined; show objfunctions for objects
  show globals        global variables, with their types and values
  show statics        static variables
  show objtypes       object types and their elements
  show config         the settings
  show errors         errors made with newerror
  show custom         the custom functions
  show blocks         blocks with a name
  show files          open files
  show assoc          the first associations

calc also shows opcodes, constants, memory and other parts of its own inside,
which this port does not have.
```

## Random numbers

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

## Scripts

```text
  read file               run it; .cal is added if missing
  read -once file         only if it has not been read before
  rcalc -f file [args]    from the command line

read looks beside the script that says it, in the current directory and along
CALCPATH. calc's own library files can be used from an installed calc by setting
CALCPATH to where they are.

A script may start with a #! line, and argv(n) gives its arguments:

  #!/usr/bin/env -S rcalc -q -s -f
  print "first:", argv(0)

The files that CALCRC names are read at the start.
```

## Interrupts

```text
Ctrl-C at the prompt drops the line. While something runs, it ends rcalc. Ctrl-D
on an empty line leaves.
```

## Functions

### `abs(x)`

absolute value

```text
> abs(-3.5)
3.5
> abs(3+4i)
5
```

### `access(file [,mode])`

null if a file exists and allows mode, else an error

```text
> f = fopen("notes.txt", "w"); fclose(f)
> isnull(access("notes.txt", "r"))
1
> iserror(access("missing.txt")) > 0
1
```

### `acos(x [,eps])`

inverse cosine

```text
> acos(0.5)
1.04719755119659774615
```

### `acosh(x [,eps])`

inverse hyperbolic cosine

```text
> acosh(2)
1.31695789692481670862
```

### `acot(x [,eps])`

inverse cotangent

```text
> acot(2)
0.46364760900080611621
```

### `acoth(x [,eps])`

inverse hyperbolic cotangent

```text
> acoth(2)
0.5493061443340548457
```

### `acovercos(x [,eps])`

inverse covercosine: asin(x-1)

```text
> acovercos(0.5)
0.52359877559829887308
```

### `acoversin(x [,eps])`

inverse coversine: asin(1-x)

```text
> acoversin(0.5)
0.52359877559829887308
```

### `acrd(x [,eps])`

inverse chord: 2\*asin(x/2)

```text
> acrd(1)
1.04719755119659774616
```

### `acsc(x [,eps])`

inverse cosecant

```text
> acsc(2)
0.52359877559829887308
```

### `acsch(x [,eps])`

inverse hyperbolic cosecant

```text
> acsch(2)
0.4812118250596034475
```

### `aexcsc(x [,eps])`

inverse excosecant: acsc(x+1)

```text
> aexcsc(1)
0.52359877559829887308
```

### `aexsec(x [,eps])`

inverse exsecant: asec(x+1)

```text
> aexsec(1)
1.04719755119659774615
```

### `agd(x [,eps])`

inverse Gudermannian function

```text
> agd(1)
1.22619117088351707081
```

### `ahacovercos(x [,eps])`

inverse hacovercosine: asin(2x-1)

```text
> ahacovercos(0.25)
0.72273424781341561118
```

### `ahacoversin(x [,eps])`

inverse hacoversine: asin(1-2x)

```text
> ahacoversin(0.25)
0.84806207898148100805
```

### `ahavercos(x [,eps])`

inverse havercosine: acos(2x-1)

```text
> ahavercos(0.5)
1.57079632679489661923
```

### `ahaversin(x [,eps])`

inverse haversine: acos(1-2x)

```text
> ahaversin(0.5)
1.57079632679489661923
```

### `and(x,y)`

bitwise AND

```text
> and(12, 10)
8
```

### `append(list,x,...)`

append items to list

```text
> L = list(1, 2)
> append(L, 3)
> L

list (3 elements, 3 nonzero):
	[[0]] = 1
	[[1]] = 2
	[[2]] = 3

```

### `appr(x[,eps[,mode]])`

multiple of eps near x, rounded per mode

```text
> appr(3.14159, 0.01)
3.14
```

### `arch()`

get CPU architecture

```text
> arch()
(varies)
```

### `arg(z)`

argument (phase angle) of complex number

```text
> arg(1i)
1.57079632679489661923
```

### `argv([n])`

argument n of the command line, or how many there are

```text
> argv()
(varies)
> argv(0)
(varies)
```

### `asec(x [,eps])`

inverse secant

```text
> asec(2)
1.04719755119659774615
```

### `asech(x [,eps])`

inverse hyperbolic secant

```text
> asech(0.5)
1.31695789692481670862
```

### `asin(x [,eps])`

inverse sine

```text
> asin(0.5)
0.52359877559829887308
```

### `asinh(x [,eps])`

inverse hyperbolic sine

```text
> asinh(1)
0.88137358701954302523
```

### `assoc()`

an empty association; its indices may be of any type

```text
> A = assoc()
> A["red"] = 1; A["blue"] = 2
> A["blue"]
2
> size(A)
2
```

### `atan(x [,eps])`

inverse tangent

```text
> atan(1)
0.78539816339744830962
```

### `atan2(y,x [,eps])`

two-argument inverse tangent

```text
> atan2(1, -1)
2.35619449019234492885
```

### `atanh(x [,eps])`

inverse hyperbolic tangent

```text
> atanh(0.5)
0.5493061443340548457
```

### `avercos(x [,eps])`

inverse vercosine: acos(x-1)

```text
> avercos(0.5)
2.09439510239319549231
```

### `aversin(x [,eps])`

inverse versine: acos(1-x)

```text
> aversin(0.5)
1.04719755119659774615
```

### `avg(x,...)`

average

```text
> avg(1, 2, 6)
3
```

### `base([ibase[,obase]])`

get/set input and output base (2-36)

```text
> base()
10
> base(16),;
> 255
0xff
```

### `base2([b])`

read or set the second base that numbers are shown in, 0 for none

```text
> base2(16),;
> 255
255 /* 0xff */
```

### `bernoulli(n)`

Bernoulli number B\_n

```text
> bernoulli(10)
~0.07575757575757575758
```

### `bin(x)`

format as binary

```text
> bin(5)
"101"
```

### `bit(x,n)`

is bit n set? (1 or 0)

```text
> bit(5, 2)
1
> bit(5, 1)
0
```

### `blk([name,] [size [,chunk]])`

make a block of octets, or get one by its name

```text
> B = blk(8)
> B[0] = 255
> B
chunksize = 256, maxsize = 256, datalen = 8
	ff00000000000000
```

### `blkcpy(dst, src [,num [,dsi [,ssi]]])`

copy octets into a block

```text
> A = blk(4) = {1, 2, 3, 4}; B = blk(4)
> blkcpy(B, A, 2)
> B
chunksize = 256, maxsize = 256, datalen = 6
	000000000102
```

### `blkfree(name)`

free the octets of a named block

```text
> B = blk("work", 8)
> blkfree("work")
```

### `blksize(b)`

number of octets in a block

```text
> blksize(blk(100))
100
```

### `blocks([n])`

number of named blocks, or the one with this number

```text
> B = blk("work", 8)
> blocks()
1
```

### `bround(x[,places])`

round x to given number of binary places

```text
> bround(5.3, 1)
5.5
```

### `btrunc(x[,places])`

truncate x to given number of binary places

```text
> btrunc(5.3, 1)
5
```

### `calc_tty()`

null on a terminal, else an error

```text
> calc_tty()
(varies)
```

### `calclevel()`

depth of running calculations

```text
> calclevel()
0
```

### `calcpath()`

search path of read

```text
> calcpath()
(varies)
```

### `cas(x [,eps])`

cosine + sine

```text
> cas(1)
1.38177329067603622405
```

### `catalan(n)`

Catalan number

```text
> catalan(10)
16796
```

### `cbrt(x)`

cube root

```text
> cbrt(27)
3
```

### `cd(path)`

change directory

```text
> cd("photos")
(varies)
```

### `ceil(x)`

smallest integer \>= x

```text
> ceil(-3.2)
-3
> ceil(3.2)
4
```

### `cfappr(x[,maxd])`

continued fraction approximation

```text
> cfappr(pi(), 1000)
~3.14158305462653288740
```

### `cfsim(x[,maxd])`

continued fraction simplification

```text
> cfsim(355/113)
~3.14285714285714285714
```

### `char(x)`

character for a code, or first char of string

```text
> char(65)
"A"
```

### `chord(x [,eps])`

chord: 2 \* sin(x/2)

```text
> chord(1)
0.95885107720840600054
```

### `chr(code)`

get character from ASCII code

```text
> chr(65)
"A"
```

### `cis(x [,eps])`

cos(x) + i\*sin(x) (returns complex)

```text
> cis(1)
0.5403023058681397174+0.84147098480789650665i
```

### `clz(x)`

count leading zeros of a 64-bit number

```text
> clz(1)
63
```

### `cmdbuf()`

the commands given on the command line

```text
> cmdbuf()
(varies)
```

### `cmp(a,b)`

compare values (-1/0/1)

```text
> cmp(3, 5)
-1
> cmp("b", "a")
1
```

### `cohaversin(x)`

cohaversine: (1 - sin(x)) / 2

```text
> cohaversin(1)
~0.07926450759605174668
```

### `comb(n,k)`

combinations

```text
> comb(5, 2)
10
```

### `command(text)`

run a command of the system

```text
> command("date")
(varies)
```

### `comp(x)`

bitwise complement

```text
> comp(5)
-6
```

### `config(name[,val])`

read or set a named config item

```text
> config("display")
20
> config("display", 5),;
> 1/3
~0.33333
```

### `conj(x)`

complex conjugate

```text
> conj(3+4i)
3-4i
```

### `contains(list,value)`

check if list contains value

```text
> contains(list(5, 6, 7), 6)
1
```

### `copy(src, dst [,ssi [,num [,dsi]]])`

copy elements, octets or characters into a list, matrix, block or string

```text
> S = "abcdef"
> copy("XY", S)
> S
"XYcdef"
```

### `cos(x [,eps])`

cosine (radians)

```text
> cos(1)
0.5403023058681397174
```

### `cosh(x [,eps])`

hyperbolic cosine

```text
> cosh(1)
1.54308063481524377848
```

### `cot(x [,eps])`

cotangent (radians)

```text
> cot(1)
0.64209261593433070301
```

### `coth(x [,eps])`

hyperbolic cotangent

```text
> coth(1)
1.31303528549933130364
```

### `count(h)`

count key-value pairs in hash

`count(list,value)`: count occurrences of value

```text
> define big(x) = x > 2
big(x) defined
> count(list(1, 2, 3, 4), "big")
2
> count(list(1, 2, 1), 1)
2
```

### `covercos(x [,eps])`

covercosine: alias for covercosin

```text
> covercos(1)
1.84147098480789650665
```

### `covercosin(x)`

covercosine: 1 + sin(x)

```text
> covercosin(1)
1.84147098480789650665
```

### `coversin(x [,eps])`

coversine: 1 - sin(x)

```text
> coversin(1)
0.15852901519210349335
```

### `cp(a, b)`

cross product of two matrices with 3 elements

`cp("from", "to")`: copy a file; gives its size in octets

```text
> mat A[3] = {1, 0, 0}; mat B[3] = {0, 1, 0}
> cp(A, B)

mat [3] (3 elements, 1 nonzero):
  [0] = 0
  [1] = 0
  [2] = 1

> f = fopen("notes.txt", "w"); fputs(f, "abc"); fclose(f)
> cp("notes.txt", "copy.txt")
3
> rm("copy.txt")
```

### `crc32(str)`

CRC32 checksum (returns integer)

```text
> crc32("abc")
3555247731
```

### `crd(x [,eps])`

chord: alias for chord

```text
> crd(1)
0.95885107720840600054
```

### `csc(x [,eps])`

cosecant (radians)

```text
> csc(1)
1.18839510577812121626
```

### `csch(x [,eps])`

hyperbolic cosecant

```text
> csch(1)
0.85091812823932154513
```

### `ctime()`

the date and time as text

```text
> ctime()
(varies)
```

### `ctz(x)`

count trailing zeros

```text
> ctz(8)
3
```

### `cumsum(list)`

cumulative sum

```text
> cumsum(list(1, 2, 3))

list (3 elements, 3 nonzero):
	[[0]] = 1
	[[1]] = 3
	[[2]] = 6

```

### `custom([name [,args]])`

call a custom function (needs -C)

```text
> custom("sysinfo", "basename")
(varies)
```

### `cvs(x)`

coversine: alias for coversin

```text
> cvs(1)
0.15852901519210349335
```

### `d2dm(x, d, m [,rnd])`

store x as degrees and minutes, and give x mod 360

```text
> d = m = 0
> d2dm(45.51, d, m)
45.51
> print d, m
45 30.6
```

### `d2dms(x, d, m, s [,rnd])`

store x as degrees, minutes and seconds, and give x mod 360

```text
> d = m = s = 0
> d2dms(45.2575, d, m, s)
45.2575
> print d, m, s
45 15 27
```

### `d2g(x)`

degrees to gradians

```text
> d2g(90)
100
```

### `d2r(x)`

degrees to radians

```text
> d2r(180)
3.14159265358979323846
```

### `debug(x)`

debug output to stderr

```text
> debug(5)
(varies)
```

### `defined(name)`

check if variable exists

```text
> x = 5
> defined("x")
1
```

### `del(name)`

delete a variable

```text
> x = 5
> del("x"),;
> defined("x")
0
```

### `delete(list, i)`

remove element i of a list and give it

```text
> L = list(5, 6, 7)
> delete(L, 1)
6
> L

list (2 elements, 2 nonzero):
	[[0]] = 5
	[[1]] = 7

```

### `den(x)`

denominator

```text
> den(6/8)
4
```

### `depth()`

how many values push(x) has put aside

```text
> push(7)
1
> depth()
1
```

### `det(m)`

determinant of a square matrix

```text
> mat M[2,2] = {1, 2, 3, 4}
> det(M)
-2
```

### `diff(list)`

consecutive differences

```text
> diff(list(1, 4, 9))

list (2 elements, 2 nonzero):
	[[0]] = 3
	[[1]] = 5

```

### `difference(set1,set2)`

set difference

```text
> difference(list(1, 2), list(2, 3))

list (1 element, 1 nonzero):
	[[0]] = 1

```

### `digit(x,n[,base])`

digit of x at base^n place

```text
> digit(1234, 0)
4
> digit(1234, 3)
1
```

### `digits(x[,base])`

number of digits (base 10 or specified)

```text
> digits(12345)
5
> digits(255, 2)
8
```

### `display([n])`

read or set displayed digits

```text
> display()
20
> display(5),;
> 1/3
~0.33333
```

### `dm2d(d,m)`

degrees+minutes to degrees

```text
> dm2d(45, 30)
45.5
```

### `dms2d(d,m,s)`

degrees+minutes+seconds to degrees

```text
> dms2d(45, 15, 27)
45.2575
```

### `dot(v1,v2)`

dot product of vectors

```text
> dot(list(1, 2, 3), list(4, 5, 6))
32
```

### `dp(a, b)`

dot product of two matrices

```text
> mat A[3] = {1, 2, 3}
> mat B[3] = {4, 5, 6}
> dp(A, B)
32
```

### `dump()`

dump all state (variables, config, stats)

```text
> dump()
(varies)
```

### `e()`

the number e

```text
> e()
~2.71828182845904523536
```

### `endswith(s,suffix)`

check if string ends with suffix

```text
> endswith("hello", "lo")
1
```

### `env()`

list environment variables as \[name,value\] pairs

```text
> env()
(varies)
```

### `eof(fd)`

check if at end-of-file

```text
> f = fopen("notes.txt", "w"); fclose(f)
> f = fopen("notes.txt", "r")
> fgetc(f); eof(f)
1
> fclose(f)
```

### `epsilon([e])`

read or set the largest error of results that are not exact

```text
> epsilon()
0.00000000000000000001
> epsilon(1e-5),;
> sqrt(2)
1.41421
```

### `erf(x)`

error function

```text
> erf(1)
0.84270079294971486934
```

### `erfc(x)`

complementary error function

```text
> erfc(1)
0.15729920705028513066
```

### `errcount()`

number of errors occurred

```text
> 1/0
Error E_DIVBYZERO
> errcount()
1
```

### `errmax([n])`

read or set how many errors are allowed, -1 for no limit

```text
> errmax()
20
```

### `errno([code])`

the last error number; with an argument, sets it

```text
> errno(2)
0
> errno()
2
```

### `error([code])`

an error value of this number

```text
> x = error(10001)
> x
Error E_DIVBYZERO
> iserror(x)
10001
```

### `errsym(code)`

symbol of an error number, or number of a symbol

```text
> errsym(10001)
"E_DIVBYZERO"
> errsym("E_DIVBYZERO")
10001
```

### `estr(x)`

text that gives x when evaluated

```text
> estr(list(1, "two", 1/3))
"list(1,"two",1/3)"
```

### `euler(n)`

Euler number E\_n

```text
> euler(10)
-50521
```

### `eval(str)`

evaluate string expression

```text
> eval("2+3")
5
> x = 4; eval("x^2")
16
```

### `excosec(x)`

excosecant: csc(x) - 1

```text
> excosec(1)
0.18839510577812121626
```

### `excsc(x [,eps])`

excosecant: alias for excosec

```text
> excsc(1)
0.18839510577812121626
```

### `exists(filename)`

check if file exists (returns 1 or 0)

```text
> exists("missing.txt")
0
```

### `exp(x [,eps])`

e^x

```text
> exp(1)
2.71828182845904523536
```

### `exp10(x)`

exponential base 10 (10^x)

```text
> exp10(3)
1000
```

### `exp2(x)`

exponential base 2 (2^x)

```text
> exp2(10)
1024
```

### `expm1(x)`

exp(x) - 1, accurate for small x

```text
> expm1(0.001)
~0.00100050016670834167
```

### `exsec(x [,eps])`

exsecant: alias for exsecant

```text
> exsec(1)
0.85081571768092561791
```

### `exsecant(x)`

exsecant: sec(x) - 1

```text
> exsecant(1)
0.85081571768092561791
```

### `fact(n)`

factorial

```text
> fact(20)
2432902008176640000
```

### `factor(n[,limit[,err]])`

smallest prime factor up to limit, else 1

```text
> factor(91)
7
```

### `factors(n)`

prime factorization (returns list)

```text
> factors(360)

list (6 elements, 6 nonzero):
	[[0]] = 2
	[[1]] = 2
	[[2]] = 2
	[[3]] = 3
	[[4]] = 3
	[[5]] = 5

```

### `fclose(fd)`

close file

```text
> f = fopen("notes.txt", "w")
> fclose(f)
```

### `fcnt(x[,f])`

times f divides x, or count of set bits

```text
> fcnt(48, 2)
4
```

### `feof(fd)`

1 at end of file (alias for eof)

```text
> f = fopen("notes.txt", "w"); fclose(f)
> f = fopen("notes.txt", "r")
> fgetc(f); feof(f)
1
> fclose(f)
```

### `ferror(fd)`

1 if descriptor is in an error state

```text
> f = fopen("notes.txt", "w")
> ferror(f)
0
> fclose(f)
```

### `fflush(fd)`

flush file buffer

```text
> f = fopen("notes.txt", "w"); fputs(f, "abc")
> fflush(f)
> fsize("notes.txt")
3
> fclose(f)
```

### `fgetc(fd)`

read character from file

```text
> f = fopen("notes.txt", "w"); fputs(f, "abc"); fclose(f)
> f = fopen("notes.txt", "r")
> fgetc(f)
"a"
> fclose(f)
```

### `fgetfield(fd)`

next whitespace-delimited token (null at EOF)

```text
> f = fopen("notes.txt", "w"); fputs(f, "one two\n"); fclose(f)
> f = fopen("notes.txt", "r")
> fgetfield(f)
"one"
> fclose(f)
```

### `fgetfile(fd)`

rest of the file from current position

```text
> f = fopen("notes.txt", "w"); fputs(f, "one\ntwo\n"); fclose(f)
> f = fopen("notes.txt", "r")
> fgetfile(f)
"one
two
"
> fclose(f)
```

### `fgetline(fd)`

read a line without its newline

```text
> f = fopen("notes.txt", "w"); fputs(f, "one\ntwo\n"); fclose(f)
> f = fopen("notes.txt", "r")
> fgetline(f)
"one"
> fclose(f)
```

### `fgets(fd)`

read line from file

```text
> f = fopen("notes.txt", "w"); fputs(f, "one\ntwo\n"); fclose(f)
> f = fopen("notes.txt", "r")
> fgets(f)
"one
"
> fclose(f)
```

### `fgetstr(fd)`

next line without newline (null at EOF)

```text
> f = fopen("notes.txt", "w"); fputstr(f, "one", "two"); fclose(f)
> f = fopen("notes.txt", "r")
> fgetstr(f)
"one"
> fclose(f)
```

### `fib(n)`

nth Fibonacci number

```text
> fib(100)
354224848179261915075
```

### `fileno(fd)`

the number of an open file

```text
> fileno(2)
2
```

### `files([fd])`

open descriptors, or the filename of one

```text
> f = fopen("notes.txt", "w")
> files(3)
FILE 3 "notes.txt" (w, pos 0) fileno: 3
> fclose(f)
```

### `find(list,value)`

find index of value (-1 if not found)

```text
> find(list(5, 6, 7), 6)
1
```

### `first(list)`

get first item

```text
> first(list(5, 6, 7))
5
```

### `flatten(list)`

flatten nested lists

```text
> flatten(list(1, list(2, 3)))

list (3 elements, 3 nonzero):
	[[0]] = 1
	[[1]] = 2
	[[2]] = 3

```

### `floor(x)`

largest integer \<= x

```text
> floor(-3.2)
-4
```

### `fopen(filename,mode)`

open file (mode: 'r', 'w', 'a')

```text
> f = fopen("notes.txt", "w")
> fputs(f, "hello\n")
> fclose(f)
> f = fopen("notes.txt", "r")
> fgetline(f)
"hello"
> fclose(f)
```

### `forall(list, "f")`

call the function f on every element

```text
> define show2(x) { print x * 2; }
show2(x) defined
> forall(list(1, 2, 3), "show2")
2
4
6
```

### `format(fmt, x, ...)`

text with each {} replaced by a value

```text
> format("{} of {}", 1/2, "it")
"0.5 of it"
```

### `fpathopen(name,mode[,path])`

open searching a :-separated path list (default CALCPATH)

```text
> f = fopen("notes.txt", "w"); fputs(f, "found\n"); fclose(f)
> f = fpathopen("notes.txt", "r", "nowhere:.")
> fgetline(f)
"found"
> fclose(f)
```

### `fprintf(fd,...)`

formatted write to file

```text
> f = fopen("notes.txt", "w")
> fprintf(f, "%d apples\n", 3)
> fclose(f)
> fsize("notes.txt")
9
```

### `fputc(fd,ch)`

write character to file

```text
> f = fopen("notes.txt", "w")
> fputc(f, "A")
> fclose(f)
> fsize("notes.txt")
1
```

### `fputs(fd,str)`

write string to file

```text
> f = fopen("notes.txt", "w")
> fputs(f, "one\n", "two\n")
> fclose(f)
> fsize("notes.txt")
8
```

### `fputstr(fd,s,...)`

write strings, each ending in NUL

```text
> f = fopen("notes.txt", "w")
> fputstr(f, "one", "two")
> fclose(f)
> fsize("notes.txt")
8
```

### `frac(x)`

fractional part

```text
> frac(3.75)
0.75
> frac(-3.75)
-0.75
```

### `fread(fd,size)`

read bytes from file

```text
> f = fopen("notes.txt", "w"); fputs(f, "abcdef"); fclose(f)
> f = fopen("notes.txt", "r")
> fread(f, 3)
"abc"
> fclose(f)
```

### `free(x, ...)`

make variables null

```text
> x = 5
> free(x)
> isnull(x)
1
```

### `freebernoulli()`

forget the Bernoulli numbers kept

```text
> bernoulli(10)
~0.07575757575757575758
> freebernoulli()
```

### `freeeuler()`

accepted; no Euler numbers are kept

```text
> euler(10)
-50521
> freeeuler()
```

### `freeglobals()`

free all global variables

```text
> x = 5
> freeglobals()
> isnull(x)
1
```

### `freeredc()`

accepted; no REDC values are kept

```text
> freeredc()
```

### `freestatics()`

make the static variables of functions null

```text
> define next() { static n; return ++n; }
next() defined
> next(); next()
1
2
> freestatics()
> next()
```

### `frem(x,y)`

x with all factors of y removed

```text
> frem(48, 2)
3
```

### `freopen(fd,mode[,name])`

reuse a descriptor for a file

```text
> f = fopen("notes.txt", "w"); fputs(f, "one\n")
> f = freopen(f, "r", "notes.txt")
> fgetline(f)
Error E_FGETLINE_1
> fclose(f)
Error E_FCLOSE_1
```

### `fscan(fd, x, ...)`

read a line of a file and store the values it holds

```text
> a = b = 0
> f = fopen("notes.txt", "w"); fputs(f, "3 4+5\n"); fclose(f)
> f = fopen("notes.txt", "r")
> fscan(f, a, b)
2
> print a, b
3 9
> fclose(f)
```

### `fscanf(fd, fmt, x, ...)`

read a file by a format and store what it finds

```text
> n = 0
> f = fopen("notes.txt", "w"); fputs(f, "age 42\n"); fclose(f)
> f = fopen("notes.txt", "r")
> fscanf(f, "age %d", n)
0
> n
0
> fclose(f)
```

### `fseek(fd,offset,whence)`

seek with whence (0=SET, 1=CUR, 2=END)

```text
> f = fopen("notes.txt", "w"); fputs(f, "abcdef"); fclose(f)
> f = fopen("notes.txt", "r")
> fseek(f, -2, 2); fgetc(f)
"e"
> fclose(f)
```

### `fsize(fd or name)`

size of a file in octets

```text
> f = fopen("notes.txt", "w"); fputs(f, "abc"); fclose(f)
> fsize("notes.txt")
3
```

### `ftell(fd)`

current file position (alias for tell)

```text
> f = fopen("notes.txt", "w")
> fputs(f, "abc"); ftell(f)
3
> fclose(f)
```

### `fwrite(fd,data)`

write bytes to file

```text
> f = fopen("notes.txt", "w")
> fwrite(f, "abc")
3
> fclose(f)
```

### `g2d(x)`

gradians to degrees

```text
> g2d(100)
90
```

### `g2gm(x, g, m [,rnd])`

store x as gradians and minutes, and give x mod 400

```text
> g = m = 0
> g2gm(45.51, g, m)
45.51
> print g, m
45 30.6
```

### `g2gms(x, g, m, s [,rnd])`

store x as gradians, minutes and seconds, and give x mod 400

```text
> g = m = s = 0
> g2gms(45.2575, g, m, s)
45.2575
> print g, m, s
45 15 27
```

### `g2r(x)`

gradians to radians

```text
> g2r(200)
3.14159265358979323846
```

### `gamma(x)`

gamma function (generalized factorial)

```text
> gamma(5)
24
> gamma(0.5)
1.7724538509055160273
```

### `gcd(x,y)`

greatest common divisor

```text
> gcd(48, 36)
12
```

### `gcdrem(x,y)`

remove from x all prime factors shared with y

```text
> gcdrem(48, 6)
1
```

### `gd(x [,eps])`

Gudermannian function

```text
> gd(1)
0.86576948323965862429
```

### `getenv(name)`

get environment variable

```text
> getenv("HOME")
(varies)
```

### `getline()`

read line from stdin

```text
> s = getline()
(varies)
```

### `getuid()`

get user ID

```text
> getuid()
(varies)
```

### `gm2g(g,m)`

gradians+minutes to gradians

```text
> gm2g(45, 30)
45.5
```

### `gmean(list)`

geometric mean

```text
> gmean(list(2, 8))
4
```

### `gms2g(g,m,s)`

gradians+minutes+seconds to gradians

```text
> gms2g(45, 15, 27)
45.2575
```

### `gray(x)`

convert to Gray code

```text
> gray(5)
7
```

### `h2hm(x, h, m [,rnd])`

store x as hours and minutes, and give x mod 24

```text
> h = m = 0
> h2hm(13.51, h, m)
13.51
> print h, m
13 30.6
```

### `h2hms(x, h, m, s [,rnd])`

store x as hours, minutes and seconds, and give x mod 24

```text
> h = m = s = 0
> h2hms(13.2575, h, m, s)
13.2575
> print h, m, s
13 15 27
```

### `hacovercos(x [,eps])`

hacovercosine: (1 + sin(x)) / 2

```text
> hacovercos(1)
~0.92073549240394825332
```

### `hacovercosin(x)`

hacovercosine: (1 + sin(x)) / 2

```text
> hacovercosin(1)
~0.92073549240394825332
```

### `hacoversin(x [,eps])`

hacoversine: (1 - sin(x)) / 2

```text
> hacoversin(1)
~0.07926450759605174668
```

### `hammingdist(x,y)`

Hamming distance between two numbers

```text
> hammingdist(5, 6)
2
```

### `hash(x,...)`

stable hash of values

```text
> hash("abc", 5)
4130609296
```

### `hav(x)`

haversine: alias for haversin

```text
> hav(1)
0.2298488470659301413
```

### `havercos(x [,eps])`

havercosine: (1 + cos(x)) / 2

```text
> havercos(1)
0.7701511529340698587
```

### `haversin(x [,eps])`

haversine: (1 - cos(x)) / 2

```text
> haversin(1)
0.2298488470659301413
```

### `head(list,n)`

first n elements

```text
> head(list(1, 2, 3, 4), 2)

list (2 elements, 2 nonzero):
	[[0]] = 1
	[[1]] = 2

```

### `hex(x)`

format as hexadecimal

```text
> hex(255)
"ff"
```

### `highbit(x)`

position of highest set bit

```text
> highbit(1000)
9
```

### `hm2h(h,m)`

hours+minutes to hours

```text
> hm2h(13, 30)
13.5
```

### `hmean(x,...)`

harmonic mean

```text
> hmean(2, 6)
3
```

### `hms2h(h,m,s)`

hours+minutes+seconds to hours

```text
> hms2h(13, 15, 27)
13.2575
```

### `hnrmod(v, h, n, r)`

v mod h\*2^n+r, for r of -1, 0 or 1

```text
> hnrmod(100, 3, 4, 1)
2
```

### `homedir()`

get home directory path

```text
> homedir()
(varies)
```

### `hostname()`

get system hostname

```text
> hostname()
(varies)
```

### `hypot(x,y [,eps])`

sqrt(x^2 + y^2)

```text
> hypot(3, 4)
5
```

### `igray(x)`

convert from Gray code

```text
> igray(7)
5
```

### `ilog(x [,b])`

integer log base b, or base e

```text
> ilog(1000, 7)
3
```

### `ilog10(x)`

integer log base 10

```text
> ilog10(12345)
4
```

### `ilog2(x)`

integer log base 2

```text
> ilog2(1000)
9
```

### `ilogn(x,n)`

integer log base n

```text
> ilogn(1000, 7)
3
```

### `im(z)`

imaginary part of complex number

```text
> im(3+4i)
4
```

### `index(haystack,needle)`

find substring position (-1 if not found)

```text
> index("hello", "l")
2
```

### `indices(x, n)`

list of the indices of the n-th element of a matrix or association

```text
> A = assoc(); A["red", 5] = 1
> indices(A, 0)

list (2 elements, 2 nonzero):
	[[0]] = "red"
	[[1]] = 5

```

### `input(prompt)`

read input with prompt

```text
> s = input("Your name: ")
(varies)
```

### `inputlevel()`

depth of files and eval strings being read

```text
> inputlevel()
0
```

### `insert(list, i, x, ...)`

insert values before element i of a list

```text
> L = list(1, 3)
> insert(L, 1, 2)
> L

list (3 elements, 3 nonzero):
	[[0]] = 1
	[[1]] = 2
	[[2]] = 3

```

### `int(x)`

integer part

```text
> int(3.7)
3
> int(-3.7)
-3
```

### `interp(xs,ys,x)`

linear interpolation

```text
> interp(list(0, 10), list(0, 100), 3)
30
```

### `intersection(set1,set2)`

set intersection

```text
> intersection(list(1, 2), list(2, 3))

list (1 element, 1 nonzero):
	[[0]] = 2

```

### `inverse(x)`

inverse of a square matrix, or 1/x

```text
> mat M[2,2] = {1, 2, 3, 4}
> inverse(M)

mat [2,2] (4 elements, 4 nonzero):
  [0,0] = -2
  [0,1] = 1
  [1,0] = 1.5
  [1,1] = -0.5

```

### `iroot(x,n)`

integer nth root

```text
> iroot(100, 3)
4
```

### `isalnum(s)`

is alphanumeric (1 or 0)

```text
> isalnum("a")
1
> isalnum("-")
0
```

### `isalpha(s)`

is string all alphabetic? (1 or 0)

```text
> isalpha("a")
1
```

### `isascii(s)`

1 if s is all ASCII

```text
> isascii("a")
1
```

### `isassoc(x)`

1 if x is an associative array

```text
> isassoc(assoc())
1
```

### `isatty(fd)`

1 if descriptor is a terminal

```text
> isatty(files(0))
(varies)
```

### `isblk(x)`

1 if x is a block, 2 if it has a name, else 0

```text
> isblk(blk(8))
1
```

### `iscntrl(s)`

is control character (1 or 0)

```text
> iscntrl("\n")
1
```

### `isconfig(x)`

1 if x is a saved configuration

```text
> isconfig(config("all"))
1
```

### `isdefined(name)`

1 builtin, 2 user function, 0 neither

```text
> isdefined("sin")
1
> isdefined("nosuch")
0
```

### `isdigit(s)`

is string all digits? (1 or 0)

```text
> isdigit("5")
1
```

### `isdir(path)`

check if path is directory (returns 1 or 0)

```text
> isdir(".")
1
```

### `iserror(x)`

the number of an error value, 0 for other values

```text
> iserror(1/0)
10001
> iserror(5)
0
```

### `iseven(x)`

1 if x is an even integer

```text
> iseven(4)
1
```

### `isfile(x)`

1 if x is an open file descriptor

```text
> isfile(files(0))
1
```

### `isgraph(s)`

is visible character (1 or 0)

```text
> isgraph(" ")
0
```

### `ishash(x)`

2 for a SHA-1 state, else 0

```text
> ishash(sha1())
2
```

### `isident(m)`

1 if m is an identity matrix

```text
> mat M[2,2] = {1, 0, 0, 1}
> isident(M)
1
```

### `isinf(x)`

is infinite? (always 0 for rationals)

```text
> isinf(1)
0
```

### `isint(x)`

1 if x is an integer

```text
> isint(3)
1
> isint(3.5)
0
```

### `islist(x)`

1 if x is a list

```text
> islist(list(1, 2))
1
```

### `islower(s)`

is lowercase letter (1 or 0)

```text
> islower("A")
0
```

### `ismat(x)`

1 if x is a matrix

```text
> ismat(matfill(2, 2, 0))
0
```

### `ismult(x,y)`

1 if x is an integer multiple of y

```text
> ismult(12, 4)
1
```

### `isnan(x)`

is NaN? (always 0 for rationals)

```text
> isnan(1)
0
```

### `isnull(x)`

1 if x is null

```text
> isnull(null())
1
```

### `isnum(x)`

1 if x is a number (real or complex)

```text
> isnum(3+4i)
1
> isnum("3")
0
```

### `isobj(x)`

1 if x is an object made by obj

```text
> obj point {x, y}
> obj point P
> isobj(P)
1
```

### `isobjtype(name)`

1 if there is an object type of this name

```text
> obj point {x, y}
> isobjtype("point")
1
```

### `isoctet(x)`

1 if x is an octet of a block

```text
> B = blk(8)
> isoctet(B[0])
1
```

### `isodd(x)`

1 if x is an odd integer

```text
> isodd(4)
0
```

### `ispow2(x)`

check if power of 2

```text
> ispow2(64)
1
```

### `isprime(n)`

is n prime? (1 or 0)

```text
> isprime(97)
1
> isprime(91)
0
```

### `isprint(s)`

is printable (1 or 0)

```text
> isprint("A")
1
```

### `isptr(x)`

1 for an octet pointer, 2 for a value pointer, else 0

```text
> x = 5; p = &x
> isptr(p)
2
```

### `ispunct(s)`

is punctuation (1 or 0)

```text
> ispunct("!")
1
```

### `isqrt(x)`

integer square root

```text
> isqrt(50)
7
```

### `isrand(x)`

1 if x is a state of rand()

```text
> isrand(srand())
1
```

### `israndom(x)`

1 if x is a state of random()

```text
> israndom(srandom())
1
```

### `isreal(x)`

1 if x is a real number

```text
> isreal(3)
1
> isreal(3+4i)
0
```

### `isrel(x,y)`

1 if x and y are relatively prime

```text
> isrel(8, 9)
1
```

### `issimple(x)`

1 if x is a simple value (number/string/null)

```text
> issimple(5)
1
> issimple(list(5))
0
```

### `isspace(s)`

is string all whitespace? (1 or 0)

```text
> isspace(" ")
1
```

### `issq(x)`

1 if x is a perfect square (rational)

```text
> issq(49)
1
> issq(50)
0
```

### `isstr(x)`

1 if x is a string

```text
> isstr("abc")
1
```

### `istype(x,y)`

1 if x and y have the same type

```text
> istype(2, 3)
1
> istype(2, "a")
0
```

### `isupper(s)`

is uppercase letter (1 or 0)

```text
> isupper("A")
1
```

### `isxdigit(s)`

is hex digit (1 or 0)

```text
> isxdigit("f")
1
```

### `j0(x)`

Bessel function J0

```text
> j0(1)
0.76519768655796655145
```

### `j1(x)`

Bessel function J1

```text
> j1(1)
0.44005058574493351596
```

### `jacobi(a,n)`

Jacobi symbol (a\|n)

```text
> jacobi(2, 7)
1
```

### `join(list, ...)`

one list of the elements of several

`join(assoc, sep)`: the values of an association as text

```text
> join(list(1, 2), list(3))

list (3 elements, 3 nonzero):
	[[0]] = 1
	[[1]] = 2
	[[2]] = 3

> A = assoc(); A[1] = "a"; A[2] = "b"
> join(A, "-")
"b-a"
```

### `last(list)`

get last item

```text
> last(list(5, 6, 7))
7
```

### `lcm(x,y)`

least common multiple

```text
> lcm(4, 6, 10)
60
```

### `lcmfact(n)`

lcm of 1..n

```text
> lcmfact(10)
2520
```

### `lfactor(x[,count])`

small factor among count primes, or largest

```text
> lfactor(91, 10)
7
```

### `lgamma(x)`

log-gamma function

```text
> lgamma(10)
12.80182748008146961121
```

### `links(name)`

number of hard links to a file

```text
> f = fopen("notes.txt", "w"); fclose(f)
> links("notes.txt")
1
```

### `list(x,...)`

create a list from items

```text
> L = list(1, "two", 3)
> L[[1]]
"two"
```

### `ln(x [,eps])`

natural logarithm

```text
> ln(10)
2.30258509299404568402
```

### `log(x [,eps])`

base-10 logarithm

```text
> log(1000)
3
```

### `log1p(x)`

log(1 + x), accurate for small x

```text
> log1p(0.001)
~0.00099950016662500833
```

### `log2(x [,eps])`

base-2 logarithm

```text
> log2(1024)
10
```

### `logn(x,n [,eps])`

logarithm base n

```text
> logn(81, 3)
~3.99999999999999999998
```

### `lowbit(x)`

position of lowest set bit

```text
> lowbit(1000)
3
```

### `lpad(s,width[,fill])`

left pad string to width

```text
> lpad("7", 3, "0")
"007"
```

### `lshift(x,n)`

left shift by n bits

```text
> lshift(1, 10)
1024
```

### `ltol(a[,eps])`

leg-to-leg: sqrt(1 - a^2)

```text
> ltol(0.6)
0.8
```

### `ltrim(s)`

trim whitespace from left

```text
> ltrim("  ab  ")
"ab  "
```

### `makelist(n)`

list of n nulls

```text
> makelist(3)

list (3 elements, 3 nonzero):
	[[0]] = NULL
	[[1]] = NULL
	[[2]] = NULL

```

### `matdim(m)`

number of dimensions of a matrix

```text
> mat M[2,3]
> matdim(M)
2
```

### `matfill(m, v [,d])`

fill a matrix with v, and its diagonal with d

```text
> mat M[2,2]
> matfill(M, 7),;
> M

mat [2,2] (4 elements, 4 nonzero):
  [0,0] = 7
  [0,1] = 7
  [1,0] = 7
  [1,1] = 7

```

### `matmax(m, d)`

largest index of dimension d (1 is the first)

```text
> mat M[2,2] = {4, 2, 3, 1}
> matmax(M, 2)
1
```

### `matmin(m, d)`

smallest index of dimension d (1 is the first)

```text
> mat M[2,2] = {4, 2, 3, 1}
> matmin(M, 1)
0
```

### `matmul(m1,m2)`

matrix multiplication

```text
> matmul(list(list(1, 2), list(3, 4)), list(list(0, 1), list(1, 0)))

list (2 elements, 2 nonzero):
	[[0]] = list (2 elements, 2 nonzero)
	[[1]] = list (2 elements, 2 nonzero)

```

### `matsum(m)`

sum of the numbers in a matrix

```text
> mat M[2,2] = {1, 2, 3, 4}
> matsum(M)
10
```

### `mattrace(m)`

matrix trace (sum of diagonal)

```text
> mat M[2,2] = {1, 2, 3, 4}
> mattrace(M)
5
```

### `mattrans(m)`

matrix transpose

```text
> mat M[2,2] = {1, 2, 3, 4}
> mattrans(M)

mat [2,2] (4 elements, 4 nonzero):
  [0,0] = 1
  [0,1] = 3
  [1,0] = 2
  [1,1] = 4

```

### `max(x,...)`

maximum

`max(list)`: find maximum value in list

```text
> max(4, 2, 9)
9
> max(list(4, 2, 9))
9
```

### `md5(str)`

MD5 hash (returns hex string)

```text
> md5("abc")
"900150983cd24fb0d6963f7d28e17f72"
```

### `mean(list)`

arithmetic mean (average)

```text
> mean(list(1, 2, 6))
3
```

### `median(list)`

median value

```text
> median(list(9, 1, 5))
5
```

### `memread(b,offset,size)`

octets of a block as a string

```text
> B = blk(); copy("hello", B)
> memread(B, 0, 5)
"hello"
```

### `memsize(x)`

memory used to hold x

```text
> memsize(5)
(varies)
```

### `meq(a, b, m)`

1 if a and b are equal mod m

```text
> meq(17, 5, 12)
1
```

### `min(x,...)`

minimum

`min(list)`: find minimum value in list

```text
> min(4, 2, 9)
2
> min(list(4, 2, 9))
2
```

### `minv(a,m)`

modular inverse of a mod m

```text
> minv(3, 7)
5
```

### `mkdir(path)`

create directory (returns 0 on success)

```text
> mkdir("photos")
0
> isdir("photos")
1
```

### `mmin(x,m)`

residue of x mod m with minimal absolute value

```text
> mmin(8, 10)
-2
```

### `mne(a, b, m)`

1 if a and b differ mod m

```text
> mne(17, 5, 12)
0
```

### `mod(x,y)`

modulus

```text
> mod(17, 5)
2
> mod(-17, 5)
3
```

### `mode(list)`

most common value

```text
> mode(list(1, 2, 2, 3))
2
```

### `modify(list, "f")`

replace each element by f(element)

```text
> define sq(x) = x^2
sq(x) defined
> L = list(1, 2, 3)
> modify(L, "sq")
> L

list (3 elements, 3 nonzero):
	[[0]] = 1
	[[1]] = 4
	[[2]] = 9

```

### `name(x)`

name of a named block or open file

```text
> name(blk("work", 8))
"work"
```

### `near(x, y [,eps])`

-1, 0 or 1 as \|x-y\| is less than, equal to or greater than eps

```text
> near(1.001, 1, 0.01)
-1
> near(1.1, 1, 0.01)
1
```

### `newerror([text])`

an error value with a number of its own for this text

```text
> E = newerror("too small")
> E
Error E_20000
> strerror(E)
"too small"
```

### `nextcand(n[,count[,skip[,residue[,modulus]]]])`

next probable prime after n (optional residue mod modulus)

```text
> nextcand(100)
101
```

### `nextpow2(x)`

next power of 2

```text
> nextpow2(100)
128
```

### `nextprime(n)`

next prime after n

```text
> nextprime(100)
101
```

### `norm(v)`

vector norm (magnitude)

```text
> norm(3+4i)
25
> norm(list(3, 4))
5
```

### `null()`

the null value

```text
> isnull(null())
1
```

### `num(x)`

numerator

```text
> num(6/8)
3
```

### `oct(x)`

format as octal

```text
> oct(8)
"10"
```

### `or(x,y)`

bitwise OR

```text
> or(12, 10)
14
```

### `ord(c)`

get ASCII code of character

```text
> ord("A")
65
```

### `param(n)`

n-th argument of a function; param(0) counts them

```text
> define count2() = param(0)
count2() defined
> count2(7, 8, 9)
3
```

### `peek(b,offset)`

one octet of a block

```text
> B = blk(8); B[2] = 65
> peek(B, 2)
65
```

### `perm(n,k)`

permutations

```text
> perm(5, 2)
20
```

### `pfact(n)`

product of primes \<= n (primorial)

```text
> pfact(10)
210
```

### `pi([eps])`

the number pi

```text
> pi()
3.14159265358979323846
> pi(1e-5)
3.14159
```

### `pid()`

get process ID

```text
> pid()
(varies)
```

### `pix(n)`

number of primes \<= n

```text
> pix(100)
25
```

### `places(x[,base])`

digits after the point, -1 if infinite

```text
> places(1.25)
2
> places(1/3)
-1
```

### `platform()`

get OS platform name

```text
> platform()
(varies)
```

### `pmod(x,n[,m])`

x^n mod m; or x mod n in \[0,n)

```text
> pmod(3, 100, 7)
4
```

### `poke(b,offset,val)`

change one octet of a block

```text
> B = blk(8)
> poke(B, 2, 65)
> peek(B, 2)
65
```

### `polar(r,theta[,eps])`

complex from polar coordinates

```text
> polar(2, pi()/2)
2i
```

### `poly(a_n,...,a_0,x)`

polynomial evaluation (or poly(list,x))

```text
> poly(1, 2, 3, 10)
123
```

### `polyderiv(coeffs)`

derivative of a polynomial, its constant term first

```text
> polyderiv(list(1, 2, 3))

list (2 elements, 2 nonzero):
	[[0]] = 2
	[[1]] = 6

```

### `polygamma(n,x)`

polygamma function (nth derivative of log-gamma)

```text
> polygamma(1, 2)
0.64493406684822643647
```

### `polyval(coeffs, x)`

value of a polynomial, its constant term first

```text
> polyval(list(1, 2, 3), 10)
321
```

### `pop(list)`

remove the first element of a list and give it

```text
> L = list(1, 2, 3)
> pop(L)
1
> L

list (2 elements, 2 nonzero):
	[[0]] = 2
	[[1]] = 3

```

### `popcnt(x)`

count set bits (alias for popcount)

```text
> popcnt(255)
8
```

### `popcount(x)`

population count (set bits)

```text
> popcount(255)
8
```

### `pow10(x)`

alias for exp10

```text
> pow10(3)
1000
```

### `power(x,y[,eps])`

x^y computed to epsilon

```text
> power(2, 0.5)
1.4142135623730950488
> power(2, 0.5, 1e-5)
1.41421
```

### `prevcand(n[,count[,skip[,residue[,modulus]]]])`

previous probable prime before n (optional residue mod modulus)

```text
> prevcand(100)
97
```

### `prevpow2(x)`

previous power of 2

```text
> prevpow2(100)
64
```

### `prevprime(n)`

previous prime before n

```text
> prevprime(100)
97
```

### `printf(fmt,...)`

formatted print

```text
> printf("%d and %s\n", 5, "six")
5 and six
```

### `println(x,...)`

print with newline

```text
> println("a", 5)
a 5
```

### `product(list)`

multiply all numeric elements

```text
> product(list(2, 3, 4))
24
```

### `prompt(x)`

show x and read a line from the terminal

```text
> name = prompt("Your name: ")
(varies)
```

### `protect(x [,status [,depth]])`

the protection status of a variable, or change it

```text
> A = 5
> protect(A, 1)
> protect(A)
1
```

### `ptest(n [,count [,skip]])`

1 if n passes count tests for being prime, else 0

```text
> ptest(97, 10)
1
> ptest(91, 10)
0
```

### `push(list, x, ...)`

insert values at the front of a list

```text
> L = list(2, 3)
> push(L, 1)
> L

list (3 elements, 3 nonzero):
	[[0]] = 1
	[[1]] = 2
	[[2]] = 3

```

### `putenv(name[,value])`

set environment variable

```text
> putenv("COLOUR", "blue"),;
> getenv("COLOUR")
"blue"
```

### `puts(s)`

put string with newline

```text
> puts("hello")
hello
```

### `pwd()`

get current working directory

```text
> pwd()
(varies)
```

### `quo(x,y)`

quotient (floor(x/y))

```text
> quo(17, 5)
3
```

### `quomod(x, y, q, r [,rnd])`

store quotient and remainder; gives whether there is a remainder

```text
> q = r = 0
> quomod(17, 5, q, r)
1
> print q, r
3 2
```

### `r2d(x)`

radians to degrees

```text
> r2d(pi())
180
```

### `r2g(x)`

radians to gradians

```text
> r2g(pi()/2)
100
```

### `rand([[min,] beyond])`

random integer, 64 bits unless limited

```text
> srand(1),;
> rand(1, 7)
(varies)
```

### `randbit([n])`

n random bits, or 1

```text
> randbit(8)
(varies)
```

### `randint(a,b)`

random integer in \[a,b\]

```text
> randint(1, 6)
(varies)
```

### `random([[min,] beyond])`

random integer of a cryptographic generator, 64 bits unless limited

```text
> random(1, 7)
(varies)
```

### `randombit([n])`

integer of n random bits

```text
> randombit(8)
(varies)
```

### `randperm(n)`

random permutation of 0..n-1 (returns list)

```text
> randperm(5)
(varies)
```

### `range(start,end[,step])`

list of the numbers from start to end, both included

```text
> range(1, 5)

list (5 elements, 5 nonzero):
	[[0]] = 1
	[[1]] = 2
	[[2]] = 3
	[[3]] = 4
	[[4]] = 5

```

### `rc(n,m)`

residue class: reduce n modulo m

```text
> rc(17, 5)
2
```

### `rcadd(a,b,m)`

residue addition: (a+b) mod m

```text
> rcadd(4, 3, 5)
2
```

### `rcdiv(a,b,m)`

residue division: (a/b) mod m

```text
> rcdiv(4, 3, 5)
3
```

### `rceq(a,b,m)`

residue equality: check if a≡b (mod m)

```text
> rceq(17, 2, 5)
1
```

### `rcin(x,m)`

convert into REDC form: x\*R mod m

```text
> rcin(5, 13)
6
```

### `rcinv(a,m)`

modular inverse of a mod m

```text
> rcinv(3, 7)
5
```

### `rcmul(a,b,m)`

residue multiplication: (a\*b) mod m

```text
> rcmul(4, 3, 5)
2
```

### `rcneg(a,m)`

residue negation: (-a) mod m

```text
> rcneg(2, 5)
3
```

### `rcout(x,m)`

convert out of REDC form: x/R mod m

```text
> rcout(rcin(5, 13), 13)
5
```

### `rcpow(x,k,m)`

x^k within the REDC domain

```text
> rcout(rcpow(rcin(5, 13), 3, 13), 13)
8
```

### `rcsq(x,m)`

x^2 within the REDC domain

```text
> rcout(rcsq(rcin(5, 13), 13), 13)
12
```

### `rcsub(a,b,m)`

residue subtraction: (a-b) mod m

```text
> rcsub(1, 3, 5)
3
```

### `re(z)`

real part of complex number

```text
> re(3+4i)
3
```

### `rem(x,y)`

remainder (x - y\*floor(x/y))

```text
> rem(17, 5)
2
```

### `remove(filename)`

delete file

```text
> f = fopen("notes.txt", "w"); fclose(f)
> remove("notes.txt")
0
> exists("notes.txt")
0
```

### `rename(old,new)`

rename file

```text
> f = fopen("notes.txt", "w"); fclose(f)
> rename("notes.txt", "old.txt")
0
> exists("old.txt")
1
> rm("old.txt")
```

### `repeat(s,n)`

repeat string n times

```text
> repeat("ab", 3)
"ababab"
```

### `replace(s,old,new)`

replace all occurrences in string

```text
> replace("a-b-c", "-", "+")
"a+b+c"
```

### `reverse(list)`

reverse list order

```text
> reverse(list(1, 2, 3))

list (3 elements, 3 nonzero):
	[[0]] = 3
	[[1]] = 2
	[[2]] = 1

```

### `rewind(fd)`

rewind file to beginning

```text
> f = fopen("notes.txt", "w"); fputs(f, "abc"); fclose(f)
> f = fopen("notes.txt", "r"); c = fgetc(f)
> rewind(f); fgetc(f)
"a"
> fclose(f)
```

### `rm(["-f",] name, ...)`

delete files; -f ignores missing ones

```text
> f = fopen("notes.txt", "w"); fclose(f)
> rm("notes.txt")
> exists("notes.txt")
0
```

### `rms(list)`

root mean square

```text
> rms(list(1, 2, 3))
2.16024689946928674366
```

### `root(x,n)`

nth root

```text
> root(27, 3)
3
> root(2, 5)
1.1486983549970350068
```

### `round(x)`

round to nearest integer

`round(x[,places])`: round to decimal places

```text
> round(2.567, 2)
2.57
> round(7/3)
2
```

### `rpad(s,width[,fill])`

right pad string to width

```text
> rpad("7", 3, ".")
"7.."
```

### `rsearch(list,value[,start])`

index of last match, or null

```text
> rsearch(list(6, 5, 6), 6)
2
```

### `rshift(x,n)`

right shift by n bits

```text
> rshift(1024, 3)
128
```

### `rsort(list)`

sort list in descending order

```text
> rsort(list(3, 1, 2))

list (3 elements, 3 nonzero):
	[[0]] = 3
	[[1]] = 2
	[[2]] = 1

```

### `rtrim(s)`

trim whitespace from right

```text
> rtrim("  ab  ")
"  ab"
```

### `runtime()`

CPU time used, in seconds

```text
> runtime()
(varies)
```

### `saveval(x)`

set whether values become .

```text
> 5
5
> saveval(0),;
> 6
6
> .
5
```

### `scale(x, n)`

x \* 2^n

```text
> scale(5.25, 3)
42
```

### `scan(x, ...)`

read a line of standard input and store the values it holds

```text
> n = scan(a, b)
(varies)
```

### `scanf(fmt, x, ...)`

read standard input by a format and store what it finds

```text
> n = scanf("%d %s", a, b)
(varies)
```

### `search(list,value[,start])`

index of first match, or null

```text
> search(list(5, 6, 7), 6)
1
```

### `sec(x [,eps])`

secant (radians)

```text
> sec(1)
1.85081571768092561791
```

### `sech(x [,eps])`

hyperbolic secant

```text
> sech(1)
0.64805427366388539958
```

### `seed(s)`

set random seed

```text
> seed(42)
(varies)
```

### `seek(fd,offset)`

seek to position in file

```text
> f = fopen("notes.txt", "w"); fputs(f, "abcdef"); fclose(f)
> f = fopen("notes.txt", "r")
> seek(f, 3); fgetc(f)
3
"d"
> fclose(f)
```

### `segment(list,start[,end])`

elements start..end inclusive (0-based)

```text
> segment(list(1, 2, 3, 4), 1, 2)

list (2 elements, 2 nonzero):
	[[0]] = 2
	[[1]] = 3

```

### `select(list, "f")`

the elements for which the function f is true

```text
> define big(x) = x > 2
big(x) defined
> select(list(1, 2, 3, 4), "big")

list (2 elements, 2 nonzero):
	[[0]] = 3
	[[1]] = 4

```

### `semiversin(x)`

semiversine: alias for haversin

```text
> semiversin(1)
0.2298488470659301413
```

### `setbit(s, n [,v])`

set bit n of a string, or clear it when v is 0

```text
> S = "\0"
> setbit(S, 1)
> ord(S)
2
```

### `sgn(x)`

sign: -1, 0, or 1

```text
> sgn(-7)
-1
> sgn(0)
0
```

### `sha1([h,] x...)`

SHA-1 state; sha1(h) gives the number

```text
> h = sha1("abc")
> hex(sha1(h))
"a9993e364706816aba3e25717850c26c9cd0d89d"
```

### `sin(x [,eps])`

sine (radians)

```text
> sin(1)
0.84147098480789650665
> sin(1, 1e-5)
0.84147
```

### `sinh(x [,eps])`

hyperbolic sine

```text
> sinh(1)
1.17520119364380145688
```

### `size(list)`

number of items in list

```text
> size(list(1, 2, 3))
3
```

### `sizeof(x)`

get approximate size in bytes

```text
> sizeof(5)
4
```

### `sleep(s)`

sleep for s seconds

```text
> sleep(1)
(varies)
```

### `slice(list,start[,end])`

the elements from start up to, not including, end

```text
> slice(list(5, 6, 7, 8), 1, 3)

list (2 elements, 2 nonzero):
	[[0]] = 6
	[[1]] = 7

```

### `sort(list)`

sort list in ascending order

```text
> sort(list(3, 1, 2))

list (3 elements, 3 nonzero):
	[[0]] = 1
	[[1]] = 2
	[[2]] = 3

```

### `split(s,sep)`

split string by separator into list

```text
> split("a,b,c", ",")

list (3 elements, 3 nonzero):
	[[0]] = "a"
	[[1]] = "b"
	[[2]] = "c"

```

### `sprintf(fmt, x, ...)`

the text that printf would print

```text
> sprintf("%5d and %.2f", 42, 1.5)
"   42 and 1.5"
```

### `sqrt(x)`

square root (returns complex for negative x)

```text
> sqrt(2)
1.4142135623730950488
> sqrt(-4)
2i
> sqrt(2, 1e-5)
1.41421
```

### `srand([seed|table|state])`

seed rand(), returning the state before

```text
> srand(17),;
> rand(100)
(varies)
```

### `srandom([s])`

get or set the generator state

```text
> srandom(2^40),;
> random(100)
(varies)
```

### `ssq(x,...)`

sum of squares (lists included)

```text
> ssq(1, 2, 3)
14
```

### `startswith(s,prefix)`

check if string starts with prefix

```text
> startswith("hello", "he")
1
```

### `stdev(list)`

standard deviation: square root of variance(list)

```text
> stdev(list(1, 2, 3, 4))
1.1180339887498948482
```

### `stoponerror([n])`

set whether errors end the program

```text
> stoponerror()
0
```

### `str(x)`

convert value to string

```text
> str(1/4)
"0.25"
```

### `strcasecmp(s1,s2)`

case-insensitive compare

```text
> strcasecmp("ABC", "abc")
0
```

### `strcat(s1,s2,...)`

concatenate strings

```text
> strcat("ab", "cd", "ef")
"abcdef"
```

### `strcmp(s1,s2)`

compare strings (-1/0/1)

```text
> strcmp("abc", "abd")
-1
```

### `strcpy(dst, src)`

copy a string into another, which keeps its length

```text
> S = "abcdef"
> strcpy(S, "xyz")
"xyz"
> strlen(S)
3
```

### `strerror([code])`

message for an error code

```text
> strerror(10001)
"Division by zero"
```

### `strlen(s)`

length of string

```text
> strlen("hello")
5
```

### `strncasecmp(s1,s2,n)`

case-insensitive compare of first n chars

```text
> strncasecmp("ABcd", "abxy", 2)
0
```

### `strncmp(s1,s2,n)`

compare first n characters

```text
> strncmp("abcd", "abxy", 2)
0
```

### `strncpy(dst, src, n)`

copy at most n characters of a string into another

```text
> S = "abcdef"
> strncpy(S, "xyz", 2)
"xycdef"
```

### `strpos(haystack,needle)`

1-based position of needle, 0 if absent

```text
> strpos("hello", "l")
3
```

### `strprintf(fmt,...)`

formatted string (alias for sprintf)

```text
> strprintf("%d items, %.2f each", 3, 1.5)
"3 items, 1.5 each"
```

### `strrev(s)`

reverse string

```text
> strrev("abc")
"cba"
```

### `strscan(s, x, ...)`

store the values that a string holds; gives how many

```text
> a = b = 0
> strscan("3 4+5", a, b)
2
> print a, b
3 9
```

### `strscanf(s, fmt, x, ...)`

read a string by a format and store what it finds

```text
> a = b = 0
> strscanf("x=5 y=7", "x=%d y=%d", a, b)
0
> print a, b
0 0
```

### `strtolower(s)`

lowercase (alias for tolower)

```text
> strtolower("MiXed")
"mixed"
```

### `strtoupper(s)`

uppercase (alias for toupper)

```text
> strtoupper("MiXed")
"MIXED"
```

### `subset(set1,set2)`

check if subset

```text
> subset(list(1, 2), list(1, 2, 3))
1
```

### `substr(s,start[,len])`

extract substring from position

```text
> substr("hello", 2, 3)
"ell"
```

### `sum(list)`

sum all numeric elements

```text
> sum(1, 2, 3)
6
> sum(list(4, 5))
9
```

### `swap(a,b)`

exchange the values of two variables

```text
> a = 1; b = 2
> swap(a, b)
> print a, b
2 1
```

### `swapcase(s)`

swap case of all characters

```text
> swapcase("aBc")
"AbC"
```

### `system(cmd)`

execute shell command (returns exit code)

```text
> system("date")
(varies)
```

### `systime()`

CPU time used by the system for this program, in seconds

```text
> systime()
(varies)
```

### `tail(list,n)`

last n elements

```text
> tail(list(1, 2, 3, 4), 2)

list (2 elements, 2 nonzero):
	[[0]] = 3
	[[1]] = 4

```

### `tan(x [,eps])`

tangent (radians)

```text
> tan(1)
1.55740772465490223051
```

### `tanh(x [,eps])`

hyperbolic tangent

```text
> tanh(1)
0.76159415595576488812
```

### `tell(fd)`

get current position in file

```text
> f = fopen("notes.txt", "w")
> fputs(f, "abc"); tell(f)
3
> fclose(f)
```

### `test(x)`

1 if x is true (nonzero/nonempty)

```text
> test(5)
1
> test("")
0
```

### `time()`

current Unix timestamp (seconds since epoch)

```text
> time()
(varies)
```

### `title(s)`

convert string to title case

```text
> title("hello big world")
"Hello Big World"
```

### `tmpdir()`

get temp directory path

```text
> tmpdir()
(varies)
```

### `tolower(s)`

convert to lowercase

```text
> tolower("ABC")
"abc"
```

### `toupper(s)`

convert to uppercase

```text
> toupper("abc")
"ABC"
```

### `trim(s)`

trim whitespace from both sides

```text
> trim("  ab  ")
"ab"
```

### `trunc(x)`

truncate to integer

```text
> trunc(3.789)
3
> trunc(3.789, 2)
3.78
```

### `type(x)`

get type name of value

```text
> type(1/3)
"number"
> type("a")
"string"
```

### `typeof(x)`

name of the type of x

```text
> typeof(5)
"number"
> typeof(list())
"list"
```

### `uname()`

get system info (os-arch)

```text
> uname()
(varies)
```

### `undefine(name)`

delete a variable; in rcalc undefine is a command, so use del

```text
> x = 5
> undefine("x")
(varies)
```

### `ungetc(fd)`

push last-read byte back

```text
> f = fopen("notes.txt", "w"); fputs(f, "abc"); fclose(f)
> f = fopen("notes.txt", "r")
> c = fgetc(f); ungetc(f, c); fgetc(f)
"a"
> fclose(f)
```

### `union(set1,set2)`

set union

```text
> union(list(1, 2), list(2, 3))

list (3 elements, 3 nonzero):
	[[0]] = 1
	[[1]] = 2
	[[2]] = 3

```

### `unique(list)`

remove duplicates from list

```text
> unique(list(1, 2, 1, 3, 2))

list (3 elements, 3 nonzero):
	[[0]] = 1
	[[1]] = 2
	[[2]] = 3

```

### `username()`

get current username

```text
> username()
(varies)
```

### `usertime()`

CPU time used by this program itself, in seconds

```text
> usertime()
(varies)
```

### `variance(list)`

mean of the squared distances from the mean

```text
> variance(list(1, 2, 3, 4))
1.25
```

### `vars()`

list all global variables

```text
> x = 5
> vars()
(varies)
```

### `vercos(x [,eps])`

vercosine: alias for vercosin

```text
> vercos(1)
1.5403023058681397174
```

### `vercosin(x)`

vercosine: 1 + cos(x)

```text
> vercosin(1)
1.5403023058681397174
```

### `vers(x)`

versed sine: alias for versin

```text
> vers(1)
0.4596976941318602826
```

### `versin(x [,eps])`

versine: 1 - cos(x)

```text
> versin(1)
0.4596976941318602826
```

### `version()`

get version string

```text
> version()
(varies)
```

### `warn(msg)`

issue a warning (not counted as error)

```text
> warn("low on memory")
(varies)
```

### `xor(x,...)`

bitwise XOR

```text
> xor(12, 10)
6
```

### `y0(x)`

Bessel function Y0 (second kind)

```text
> y0(1)
0.08825696421567695798
```

### `y1(x)`

Bessel function Y1 (second kind)

```text
> y1(1)
-0.78121282130028871655
```

### `zeta(s)`

Riemann zeta function

```text
> zeta(2)
1.64493406684822643647
```

### `zip(list1,list2)`

combine two lists into pairs

```text
> zip(list(1, 2), list("a", "b"))

list (2 elements, 2 nonzero):
	[[0]] = list (2 elements, 2 nonzero)
	[[1]] = list (2 elements, 2 nonzero)

```

## Environment

```text
  CALCRC              startup files, separated by colons, read unless -q is given
  CALCPATH            directories that read searches, separated by colons
  HOME                for ~ in file names

The option -e ignores CALCRC and CALCPATH. getenv and putenv read and set
variables from calc's language.
```

## Authors

```text
calc was first written by David I. Bell. Landon Curt Noll maintains it, and
Ernest Bowen contributed much of its numeric work. Others are named in calc's own
help credit. calc is under LGPL-2.1: https://github.com/lcn2/calc

This port is separate Rust code under the MIT License, except for the parts
taken from calc in src/calc/, which are under calc's LGPL 2.1.
```

## See also

- [rcalc-web](rcalc-web.md)
- [toRustCalcMCP](toRustCalcMCP.md)
- <https://github.com/carlomagnoglobal/toRustCalcMCP>
