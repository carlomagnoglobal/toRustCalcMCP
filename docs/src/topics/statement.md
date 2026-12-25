# Statements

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
