# tell

```text
tell(fd)
```

Get current position in file.

## Example

```text
> f = fopen("notes.txt", "w")
> fputs(f, "abc"); tell(f)
3
> fclose(f)
```

`rhelp tell` shows this in `rcalc`.

[All of them](README.md)
