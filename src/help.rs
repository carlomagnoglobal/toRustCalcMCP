//! Help: calc's own texts (see `calc/help.rs`), and this port's topics, which
//! `rhelp` shows.
//!
//! In a topic, a line that starts with `  > ` is input and what follows it is
//! the output; the tests run them all.

pub const TOPICS: &[&str] = &[
    "intro",
    "usage",
    "command",
    "environment",
    "builtin",
    "define",
    "statement",
    "expression",
    "operator",
    "variable",
    "number",
    "config",
    "type",
    "list",
    "string",
    "mat",
    "assoc",
    "obj",
    "file",
    "block",
    "pointer",
    "error",
    "protect",
    "show",
    "rand",
    "resource",
    "interrupt",
    "mcp",
    "credit",
];

/// The help on `name`: calc's, or else this port's.
pub fn find(name: &str) -> Result<String, String> {
    let wanted = if name.is_empty() { "help" } else { name };
    let missing = match crate::calc::help::topic(wanted) {
        Ok(text) => return Ok(text),
        Err(missing) => missing,
    };
    if wanted == "rcalc" {
        return own("");
    }
    if let Some(text) = topic(wanted.strip_prefix("rcalc/").unwrap_or(wanted)) {
        return Ok(format!("{text}\n"));
    }
    let entry = crate::builtins::catalog().iter();
    let entry = entry.clone().find(|(known, ..)| *known == wanted);
    entry
        .map(|(_, usage, about)| format!("{usage}\n    {about}\n"))
        .ok_or(missing)
}

/// This port's own help on `name`, as `rhelp` shows it: the command, the
/// function and the topic of that name, or else what has to do with it.
pub fn own(name: &str) -> Result<String, String> {
    let wanted = name.trim();
    if wanted.is_empty() {
        let title = |topic: &&str| {
            let text = self::topic(topic).unwrap_or_default().trim_start();
            let title = text.lines().next().unwrap_or_default().to_lowercase();
            format!("  {topic:<13}{}\n", title.replace("mcp", "MCP"))
        };
        let topics: String = TOPICS.iter().map(title).collect();
        return Ok(format!(
            "This port's own help. rhelp NAME shows a topic:\n\n{topics}\n\
             rhelp NAME also shows a command or a function, with examples, rhelp WORD finds\n\
             those about something, and rhelp all shows everything. help NAME shows calc's\n\
             own help.\n"
        ));
    }
    let entries = crate::reference::entries();
    if wanted == "all" {
        let topics = TOPICS.iter().filter_map(|name| self::topic(name));
        let topics = topics.map(|text| format!("{}\n\n", text.trim_start()));
        let entries = entries.iter().map(|entry| format!("{}\n", entry.text()));
        return Ok(topics.chain(entries).collect());
    }
    let named = entries.iter().filter(|entry| entry.name == wanted);
    let mut parts: Vec<String> = named.map(|entry| entry.text()).collect();
    let sign = parts.is_empty() && wanted.chars().all(|c| c.is_ascii_punctuation());
    let topic = topic(if sign { "operator" } else { wanted });
    parts.extend(topic.map(|text| format!("{}\n", text.trim_start())));
    if !parts.is_empty() {
        return Ok(parts.join("\n"));
    }
    let part = wanted.to_lowercase();
    let found: String = entries
        .iter()
        .filter(|entry| entry.brief().to_lowercase().contains(&part))
        .map(|entry| entry.brief())
        .collect();
    match found.is_empty() {
        true => Err(format!("no help on \"{wanted}\"; rhelp lists the topics")),
        false => Ok(format!("About \"{wanted}\":\n\n{found}")),
    }
}

/// Whether `rest`, what follows the word `rhelp`, makes it the command and not
/// a variable of that name.
pub fn asks_own(rest: &str, variable: bool) -> bool {
    let rest = rest.trim_start_matches([' ', '\t']);
    match rest.chars().next() {
        None | Some('\n' | ';') => !variable,
        Some('!' | '?') => !variable,
        Some(c) => c.is_alphanumeric() || "_\"'$".contains(c),
    }
}

/// Show a text on the terminal, through `$PAGER` as calc does.
pub fn page(text: &str) {
    use std::io::{IsTerminal, Write};
    let chosen = std::env::var("PAGER").unwrap_or_default();
    let pager = match chosen.trim() {
        "" => "less",
        chosen => chosen,
    };
    let (shell, option) = match cfg!(windows) {
        true => ("cmd", "/C"),
        false => ("sh", "-c"),
    };
    let start = || {
        std::process::Command::new(shell)
            .args([option, pager])
            .stdin(std::process::Stdio::piped())
            .spawn()
            .ok()
    };
    let mut child = match std::io::stdout().is_terminal() {
        true => start(),
        false => None,
    };
    let Some(child) = &mut child else {
        return print!("{text}");
    };
    if let Some(mut input) = child.stdin.take() {
        // The reader may leave before the end.
        let _ = input.write_all(text.as_bytes());
    }
    // 127: the shell found no such program.
    if child.wait().is_ok_and(|status| status.code() == Some(127)) {
        print!("{text}");
    }
}

pub fn topic(name: &str) -> Option<&'static str> {
    Some(match name.to_ascii_lowercase().as_str() {
        "intro" | "overview" => INTRO,
        "usage" | "options" => USAGE,
        "command" | "commands" => COMMAND,
        "environment" => ENVIRONMENT,
        "builtin" | "builtins" => BUILTIN,
        "define" | "function" => DEFINE,
        "statement" | "statements" => STATEMENT,
        "expression" | "expressions" => EXPRESSION,
        "operator" | "operators" => OPERATOR,
        "variable" | "variables" => VARIABLE,
        "number" | "numbers" => NUMBER,
        "config" | "configuration" => CONFIG,
        "type" | "types" => TYPE,
        "list" | "lists" => LIST,
        "string" | "strings" => STRING,
        "mat" | "matrix" | "matrices" => MAT,
        "assoc" | "hash" => ASSOC,
        "obj" | "object" => OBJ,
        "file" | "fileio" => FILE,
        "block" | "blocks" => BLOCK,
        "pointer" | "pointers" => POINTER,
        "error" | "errors" => ERROR,
        "protect" => PROTECT,
        "show" => SHOW,
        "rand" | "random" => RAND,
        "resource" | "script" | "read" => RESOURCE,
        "interrupt" => INTERRUPT,
        "mcp" => MCP,
        "credit" | "credits" => CREDIT,
        _ => return None,
    })
}

const INTRO: &str = r##"
INTRODUCTION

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
"##;

const USAGE: &str = r##"
COMMAND LINE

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
"##;

const COMMAND: &str = r##"
COMMANDS AT THE PROMPT

  help [name]         calc's own help on a topic
  rhelp [name]        this port's help: a topic, a function or a word to find
  show [kind]         what the session holds; see rhelp show
  read file           run a calc script; read -once runs it only one time
  write file          save the global variables and functions as a script
  cd [directory]      change directory, or go home
  ! command           run a shell command (at a prompt only)
  quit, exit          leave; quit "text" prints the text first
  abort ["text"]      leave whatever is running and return to the prompt

The option -m decides whether files may be read or written and programs run.
"##;

const ENVIRONMENT: &str = r##"
ENVIRONMENT VARIABLES

  CALCRC              startup files, separated by colons, read unless -q is given
  CALCPATH            directories that read searches, separated by colons
  HOME                for ~ in file names

The option -e ignores CALCRC and CALCPATH. getenv and putenv read and set
variables from calc's language.
"##;

const BUILTIN: &str = r##"
BUILTIN FUNCTIONS

Every builtin of calc is here, together with this port's own. show builtin lists
them, and help NAME describes one. Some by subject:

  Rounding         appr round bround trunc btrunc int frac ceil floor cfappr cfsim
  Whole numbers    gcd lcm mod quo quomod pmod minv fact comb perm fib factor
                   isprime ptest nextprime prevprime nextcand prevcand jacobi
  Roots and logs   sqrt root isqrt iroot exp ln log log2 logn ilog ilog2 ilog10
  Trigonometry     sin cos tan cot sec csc and their inverses with a in front;
                   the same with h at the end; versin haversin exsec crd cas cis gd
  Angles           d2r r2d g2r r2g d2g g2d d2dms dms2d h2hms hms2h
  Complex          re im conj arg abs norm polar
  Bits             and or xor comp bit setbit highbit lowbit popcnt
  Strings          size strlen substr strcat strpos strscan strtoupper char ord
  Lists            list append push pop insert delete remove head tail segment
                   join sort reverse search rsearch makelist select count
  Matrices         mat det inverse mattrans mattrace matfill matsum dp cp
  Associations     assoc indices delete search
  Blocks           blk blkcpy blkfree blocks copy
  Files            fopen fclose fgets fgetline fprintf fputs fseek ftell files
  Random numbers   rand randbit srand random randombit srandom seed
  Hashing          sha1 hash
  Session          config display epsilon base errcount errmax eval protect

This port adds, among others:

  Statistics       mean median mode variance stdev cumsum
  Special          gamma lgamma erf erfc zeta j0 j1 y0 y1
  Strings          trim split replace lpad rpad title
  Lists            range unique zip flatten union intersection
  Hashing          md5 crc32
  System           hostname pid pwd platform exists mkdir
"##;

const DEFINE: &str = r##"
DEFINING FUNCTIONS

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
"##;

const STATEMENT: &str = r##"
STATEMENTS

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
"##;

const EXPRESSION: &str = r##"
EXPRESSIONS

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
"##;

const OPERATOR: &str = r##"
OPERATORS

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
"##;

const VARIABLE: &str = r##"
VARIABLES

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
"##;

const NUMBER: &str = r##"
NUMBERS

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
"##;

const CONFIG: &str = r##"
SETTINGS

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
"##;

const TYPE: &str = r##"
TYPES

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
"##;

const LIST: &str = r##"
LISTS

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
"##;

const STRING: &str = r##"
STRINGS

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
"##;

const MAT: &str = r##"
MATRICES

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
"##;

const ASSOC: &str = r##"
ASSOCIATIONS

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
"##;

const OBJ: &str = r##"
OBJECTS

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
"##;

const FILE: &str = r##"
FILES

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
"##;

const BLOCK: &str = r##"
BLOCKS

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
"##;

const POINTER: &str = r##"
POINTERS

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
"##;

const ERROR: &str = r##"
ERRORS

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
"##;

const PROTECT: &str = r##"
PROTECT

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
"##;

const SHOW: &str = r##"
SHOW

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
"##;

const RAND: &str = r##"
RANDOM NUMBERS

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
"##;

const RESOURCE: &str = r##"
SCRIPTS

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
"##;

const INTERRUPT: &str = r##"
INTERRUPTS

Ctrl-C at the prompt drops the line. While something runs, it ends rcalc. Ctrl-D
on an empty line leaves.
"##;

const MCP: &str = r##"
MCP SERVER

toRustCalcMCP --mcp speaks JSON-RPC 2.0, one message to a line, on standard input
and output. Its tools:

  calc_eval        expression; mode, digits and epsilon for this call only
  calc_config      action get or set; mode, digits, epsilon, ibase, obase
  calc_functions   filter: part of a name
  calc_session     action reset or state

mode is real, frac, int, hex, oct, bin, sci or eng. The session keeps variables
and functions between calls until it is reset.

  {"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}
  {"jsonrpc":"2.0","method":"notifications/initialized"}
  {"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"calc_eval",
   "arguments":{"expression":"2^256"}}}

(each message on one line). A result has text and structuredContent; an error in
the expression sets isError. A message without an id gets no answer.
"##;

const CREDIT: &str = r##"
CREDIT

calc was first written by David I. Bell. Landon Curt Noll maintains it, and
Ernest Bowen contributed much of its numeric work. Others are named in calc's own
help credit. calc is under LGPL-2.1: https://github.com/lcn2/calc

This port is separate Rust code under the MIT License, except for the parts
taken from calc in src/calc/, which are under calc's LGPL 2.1.
"##;
