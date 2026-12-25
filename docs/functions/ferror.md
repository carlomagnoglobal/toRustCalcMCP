# ferror

```text
ferror(fd)
```

1 if descriptor is in an error state.

## Example

```text
> f = fopen("notes.txt", "w")
> ferror(f)
0
> fclose(f)
```

`rhelp ferror` shows this in `rcalc`; `help ferror` shows calc's own text.

[All of them](README.md)
