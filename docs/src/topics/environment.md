# Environment variables

```text
  CALCRC              startup files, separated by colons, read unless -q is given
  CALCPATH            directories that read searches, separated by colons
  HOME                for ~ in file names
  RCALC_RAND_DIGITS   a file with the digits behind calc's default rand() table;
                      see help rand

The option -e ignores CALCRC and CALCPATH. getenv and putenv read and set
variables from calc's language.
```
