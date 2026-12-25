# fprintf

```text
fprintf(fd,...)
```

Formatted write to file.

## Example

```text
> f = fopen("notes.txt", "w")
> fprintf(f, "%d apples\n", 3)
> fclose(f)
> fsize("notes.txt")
9
```

`rhelp fprintf` shows this in `rcalc`; `help fprintf` shows calc's own text.

[All of them](README.md)
