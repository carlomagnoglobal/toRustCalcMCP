# Variables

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
