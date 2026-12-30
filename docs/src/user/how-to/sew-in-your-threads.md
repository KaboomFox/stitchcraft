# Sew in the threads you have

A design comes in the colours it was drawn in. `--thread` sews another thread in the place of one of them, and moves no stitch:

<!-- shot: other-threads -->
| as drawn | in other threads |
|:-:|:-:|
| ![The badge twice, the same in every stitch. As drawn it is a red disc with a blue square on it and a gold disc in the middle. In other threads the disc is dark blue, the square is cream and the disc in the middle is red., as drawn](../../images/generated/other-threads-1.png) | ![The badge twice, the same in every stitch. As drawn it is a red disc with a blue square on it and a gold disc in the middle. In other threads the disc is dark blue, the square is cream and the disc in the middle is red., in other threads](../../images/generated/other-threads-2.png) |
<!-- /shot -->

*Every stitch is where it was. The threads alone are others.*

First plan the design as it is. `stitch plan` lists its threads, each with its colour:

```console
{{#include ../reference/generated/plan-threads.txt}}
```

Then say which colour to change, and to which thread:

```console
{{#include ../reference/generated/plan-other-threads.txt}}
```

The thread is one of the machine's by its name, which `stitch palette` lists, or any colour as `#rrggbb`. The option works for
`stitch lettering` too.

## A file you already have

`stitch convert` gives a finished machine file other threads, at once and without the design it came from. `stitch inspect` lists the
file's threads. `--preview` draws the result:

```sh
stitch convert badge.pes -o badge-blue.pes --thread "1=Prussian Blue" --preview badge-blue.png
```

Here the thread is given by its place in the list, which works in every command that takes `--thread`. A machine file has the
machine's own threads, those nearest the design's colours, and `stitch inspect` lists their colours.

## One thread for more colours

Give 2 colours the same thread, and it goes on the machine once. Where the machine cuts the thread itself, it does so between the
parts. The PE800 cuts at a thread change and at no jump, so there it stops, cuts, and waits for the start button. Leave the thread
on, and press it.

## One change after another

Each `--thread` changes what the one before left. To swap 2 colours, put one of them aside first, in a colour the design hasn't:

```sh
stitch plan badge.svg --thread '#c8102e=#010203' --thread '#1f4e9c=#c8102e' --thread '#010203=#1f4e9c' -o badge.pes
```

For a colour that isn't in the design, the warning `SC-W0507` lists those that are, and the design sews as it is.
