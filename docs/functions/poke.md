# poke

```text
poke(b,offset,val)
```

Change one octet of a block.

## Example

```text
> B = blk(8)
> poke(B, 2, 65)
> peek(B, 2)
65
```

`rhelp poke` shows this in `rcalc`.

[All of them](README.md)
