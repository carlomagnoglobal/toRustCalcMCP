# fopen

```text
fopen(filename,mode)
```

Open file (mode: 'r', 'w', 'a').

## Example

```text
> f = fopen("notes.txt", "w")
> fputs(f, "hello\n")
> fclose(f)
> f = fopen("notes.txt", "r")
> fgetline(f)
"hello"
> fclose(f)
```

`rhelp fopen` shows this in `rcalc`; `help fopen` shows calc's own text.

[All of them](README.md)
