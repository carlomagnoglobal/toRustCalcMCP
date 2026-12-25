# read

```text
read [-once] file ...
```

Run calc scripts; -once skips one that has been read.

## Example

```text
> f = fopen("half.cal", "w"); fputs(f, "define half(x) = x/2;\n"); fclose(f)
> read half.cal
half(x) defined
> half(10)
5
```

`rhelp read` shows this in `rcalc`; `help read` shows calc's own text.

[All of them](README.md)
