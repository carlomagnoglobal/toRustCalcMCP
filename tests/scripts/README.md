# Scripts compared with calc

Each `NAME.cal` was written for this port, and `NAME.out` is what the installed
calc 2.15.1.0 printed for it on standard output:

```sh
calc -q -p -c < NAME.cal > NAME.out 2> NAME.err
```

Where there is a `NAME.err`, what goes to standard error is compared too. In
`files/`, `main.txt` is run the same way from that folder and reads the others.

`test_scripts_print_what_calc_prints` in `tests/integration.rs` runs them all.
