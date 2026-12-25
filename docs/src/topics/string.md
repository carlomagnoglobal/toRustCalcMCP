# Strings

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
