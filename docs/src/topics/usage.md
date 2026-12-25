# Command line

```text
  rcalc [options] [--] [commands ...]
  toRustCalcMCP --mcp

With commands, rcalc runs them and stops. Without, it reads standard input: at
a terminal it prompts and keeps a history.

  -c          go on after an error
  -C          allow custom()
  -d          no messages about resource files and libraries
  -D c:r:u    set the calc, resource and user debug levels
  -e          ignore CALCRC, CALCPATH and other settings in the environment
  -f file     run a file; it must be the last option, and what follows is
              left for argv() when -s is given
  -h          a short summary
  -i          read standard input after the commands
  -m 0..7     what is allowed: 4 reading, 2 writing, 1 running programs
  -m MODE     show numbers as real, frac, int, hex, oct, bin, sci or eng
  -O          start with calc's old settings
  -p          read commands from standard input, without a prompt
  -q          skip the startup files
  -s          the arguments are for argv(), not commands
  -u          accepted; output is never held back
  -v          the version

Examples:

  rcalc '2^256'
  rcalc -m frac '1/3 + 1/6'
  echo '3 * 4' | rcalc -p
  rcalc -q -f script.cal

An error ends the run, with exit status 1, unless -c is given.

See also: rhelp environment, rhelp command, rhelp mcp.
```
