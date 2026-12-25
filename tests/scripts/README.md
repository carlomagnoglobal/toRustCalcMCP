# Scripts compared with calc

Each `NAME.cal` was written for this port, and `NAME.out` is what the installed
calc 2.15.1.0 printed for it on standard output:

```sh
calc -q -p -c < NAME.cal > NAME.out 2>/dev/null
```

`test_scripts_print_what_calc_prints` in `tests/integration.rs` runs them all.
