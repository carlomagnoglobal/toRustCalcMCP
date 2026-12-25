# ungetc

```text
ungetc(fd)
```

Push last-read byte back.

## Example

```text
> f = fopen("notes.txt", "w"); fputs(f, "abc"); fclose(f)
> f = fopen("notes.txt", "r")
> c = fgetc(f); ungetc(f, c); fgetc(f)
"a"
> fclose(f)
```

`rhelp ungetc` shows this in `rcalc`.

[All of them](README.md)
