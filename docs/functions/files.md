# files

```text
files([fd])
```

Open descriptors, or the filename of one.

## Example

```text
> f = fopen("notes.txt", "w")
> files(3)
FILE 3 "notes.txt" (w, pos 0) fileno: 3
> fclose(f)
```

`rhelp files` shows this in `rcalc`; `help files` shows calc's own text.

[All of them](README.md)
