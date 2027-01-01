# Draw a name in VectorCraft as it sews

<!-- implements: apps/stitchcraft-vc-plugin/src/letters.rs -->

StitchCraft Letters draws a name or a few words in stitches while you type them. What stands on the canvas is what the machine sews.

<!-- shot: letters-greeting -->
![The words Happy Birthday in VectorCraft, drawn in blue satin stitches.](../../images/generated/letters-greeting.png)
<!-- /shot -->

*A greeting in Ink/Stitch Small Font, at 160 percent.*

## Draw the words

1. Install `stitchcraft-letters.wasm` and the 3 effects StitchCraft Satin, Stroke and Fill ([install](../install.md)). VectorCraft 0.25 or later is needed.
2. Choose **Object › Plug-ins › StitchCraft Letters**.
3. Type the words. The letters are drawn as you type.
4. Choose a font, a thread and a size, and press **OK**.
5. Move the letters to where you want them.

To change the words later, select the letters and choose **Object › Plug-ins › Edit Generated Art**. The dialog opens with the words in it.

[The fonts](letter-in-vectorcraft.md#which-fonts-there-are) are shown sewn there, with the sizes each one sews at. The dialog refuses a size outside those and says which ones fit. Auberge Small and Pacificlo Tiny sew only smaller than 100 percent, and open at their greatest size.

## Bend a name

**Bend** makes an arch of the words. 90 is a gentle arch and 180 half a circle. A number below 0 bends the words the other way, as under a round logo.

<!-- shot: letters-bent -->
![The name Rose in a joined script, in red satin stitches, bent like an arch.](../../images/generated/letters-bent.png)
<!-- /shot -->

*Bent by 100 degrees, in Pacificlo.*

## Several lines

The dialog has a row for each of 3 lines. **Align** puts them in the middle or at one side.

<!-- shot: letters-lines -->
![The name Lou in bold green letters with the number 2027 below its middle.](../../images/generated/letters-lines.png)
<!-- /shot -->

*2 lines in Barstitch Bold, centred.*

## A longer text

VectorCraft lets a plug-in work for a moment only, which is enough for 12 to 44 letters. How many depends on the font, and a little on the size. Past that the dialog says `plug-in exceeded its instruction budget`. Then draw the text in 2 pieces.
You can also set **Plug-in Instruction Budget** to **Large** in VectorCraft's preferences.

For a page of text, make a text object and give it the effect [StitchCraft Lettering](letter-in-vectorcraft.md). It keeps the look of the text on the canvas, and the export sews it.

## Without VectorCraft

`stitch lettering` [bends a text](set-text-in-a-font.md#bend-the-text) too, and makes the machine file straight away. An agent has the same option in its tool `lettering`.
The simple app has **Arched up** and **Arched down** above the letters to choose from.
