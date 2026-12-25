# fread

```text
fread(fd,size)
```

Read bytes from file.

## Example

```text
> f = fopen("notes.txt", "w"); fputs(f, "abcdef"); fclose(f)
> f = fopen("notes.txt", "r")
> fread(f, 3)
"abc"
> fclose(f)
```

`rhelp fread` shows this in `rcalc`.

[All of them](README.md)
