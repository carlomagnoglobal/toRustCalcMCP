# memread

```text
memread(b,offset,size)
```

Octets of a block as a string.

## Example

```text
> B = blk(); copy("hello", B)
> memread(B, 0, 5)
"hello"
```

`rhelp memread` shows this in `rcalc`.

[All of them](README.md)
