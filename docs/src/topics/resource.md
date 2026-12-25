# Scripts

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
