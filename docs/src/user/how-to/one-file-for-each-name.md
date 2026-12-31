# Make one file for each name

`stitch names` makes a machine file for each name you give it: the shirts of a team, or a tag for each pet.

<!-- shot: one-for-each-name -->
![The same orange cat's face on a beige disc in a blue ring, 4 times in 2 rows, each with another name under it in blue script letters. The names are Biscuit, Bo, Zoë and Olive.](../../images/generated/one-for-each-name.png)
<!-- /shot -->

*One design and 4 names. Each is a file of its own.*

Put the names in a text file, one on each line, and say where the files go:

```sh
stitch names --list pets.txt --font pacificlo --height 14 --design cat.pes --folder pets --preview pets.png
```

The folder then has `Biscuit.pes`, `Bo.pes`, `Zoë.pes` and `Olive.pes`, in the file type your machine reads. `pets.png` shows all of them in one picture. A few names
fit on the command line: `stitch names Biscuit Bo Zoë Olive`, and then the options.

- **`--design`** is a machine file that goes with every name. Without it you get the names alone. The name lies below the design, or where
  `--place`, `--gap` and `--at` put it, as in [`stitch join`](join-designs.md#place-the-second-design).
- **`--patch circle`** makes [a patch](make-a-patch.md) of each. The circles are all as large as the largest of them, and so are rectangles.
- **`--bend 120`** arches each name, as [`stitch lettering`](set-text-in-a-font.md#bend-the-text) does.
- **`--thread 1=Red`** sews the names in another thread, and `--design-thread 1=Red` changes the design's first one.
- **`--profile`** is [your machine](fit-the-hoop.md).

## A name that is too long

The letters are as tall in one file as in the next. When a name is too long for the hoop, `stitch` says which one it is and doesn't write a file:

```console
error SC-E0701: “Christopher Alexander”: The design is 190.9 × 28.0 mm, but the Brother PE800 with its 5 × 7 in hoop sews at most 130 × 180 mm.
nothing was written
```

Then choose:

- **All the same.** Give a smaller `--height` for all of them.
- **That one smaller.** Add `--fit`. The others keep their size, and the list that is printed says which name is smaller and how tall its letters are.
- **2 lines.** Write `Christopher\nAlexander`.

A letter that the font doesn't have is left out, and `SC-W1107` says for which names. Look at the picture before you sew 30 shirts.

In the simple app, make the design with one name, press **More names like this** and type the others.

An agent has the same command as the tool `names` of [`stitch mcp`](use-stitch-from-a-program.md), and gets the picture of all of them back.
