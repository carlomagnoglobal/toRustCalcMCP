# fpathopen

```text
fpathopen(name,mode[,path])
```

Open searching a :-separated path list (default CALCPATH).

## Example

```text
> f = fopen("notes.txt", "w"); fputs(f, "found\n"); fclose(f)
> f = fpathopen("notes.txt", "r", "nowhere:.")
> fgetline(f)
"found"
> fclose(f)
```

`rhelp fpathopen` shows this in `rcalc`; `help fpathopen` shows calc's own text.

[All of them](README.md)
