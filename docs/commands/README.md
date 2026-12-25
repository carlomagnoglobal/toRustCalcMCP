# Commands

29 in all, each with an example. [Functions](../functions/README.md).

Made by `tests/reference.rs`; do not edit.

| Usage | What it does |
|---|---|
| [`help [name ...]`](help.md) | calc's own help on a topic; $x stands for the name in the variable x |
| [`man [name ...]`](man.md) | the same as help |
| [`? [name]`](question-mark.md) | the same as help, at the prompt only |
| [`rhelp [name]`](rhelp.md) | this port's help on a topic, a command or a function; rhelp all shows everything |
| [`show kind`](show.md) | what the session holds; see rhelp show |
| [`read [-once] file ...`](read.md) | run calc scripts; -once skips one that has been read |
| [`write file`](write.md) | save the global variables and functions as a script |
| [`cd [directory]`](cd.md) | change directory, or go home |
| [`! command`](shell.md) | run a command of the system, at the prompt only |
| [`quit ["text"]`](quit.md) | leave, or end the script or eval that is running; the text is printed first |
| [`exit ["text"]`](exit.md) | the same as quit |
| [`abort ["text"]`](abort.md) | stop whatever is running and return to the prompt |
| [`print value, value : value`](print.md) | print values; a comma leaves a space, a colon none, and a last one keeps the line open |
| [`define name(a, b = value) = expression;  define name(a) { ... }`](define.md) | make a function |
| [`undefine name ... or undefine * or undefine static name`](undefine.md) | remove functions, all of them, or a static name |
| [`return [value]`](return.md) | leave a function with a value |
| [`if (test) statement [else statement]`](if.md) | choose |
| [`for (start; test; step) statement`](for.md) | repeat with a counter |
| [`while (test) statement`](while.md) | repeat while the test is true |
| [`do statement while (test)`](do.md) | repeat, testing at the end |
| [`break`](break.md) | leave the loop or the switch |
| [`continue`](continue.md) | go on with the next round of the loop |
| [`switch (value) { case a: ... default: ... }`](switch.md) | choose by value |
| [`goto label`](goto.md) | go on at a label of the same function |
| [`global name [= value], ...`](global.md) | declare global variables |
| [`local name [= value], ...`](local.md) | declare variables of a function |
| [`static name [= value], ...`](static.md) | declare variables that a function or file keeps |
| [`mat name[size, ...] [= {values}]`](mat.md) | make a matrix |
| [`obj type {elements};  obj type name [= {values}]`](obj.md) | declare a type of object, or make one |
