# Your own REAPER theme, step by step

[Русская версия](tutorial.ru.md) · [Back to the front page](../README.md)

Nine short steps, about two minutes on the video. Every step builds on the previous one, and at the end the
theme is running in REAPER. Nothing can break: **Ctrl+Z** undoes any change, and your REAPER stays as it is until
you press *Apply in REAPER*.

[![Video: your own REAPER theme in two minutes](media/tutorial-en.png)](https://cdn.jsdelivr.net/gh/maxbaydi/reaforge@main/docs/media/tutorial-en.mp4)

[Start](#1-start-a-theme) · [Colors](#2-set-the-colors) · [Buttons](#3-change-the-buttons) ·
[Right-click](#4-right-click) · [Move](#5-move-and-resize) · [Clips](#6-shape-the-clips) ·
[Mixer](#7-tune-the-mixer) · [Toolbar](#8-toolbar-tabs-piano-keys) · [REAPER](#9-turn-it-on-in-reaper) ·
[What next](#what-next)

## 1. Start a theme

![Pressing New, choosing the template, typing the theme name](media/start-en.gif)

1. Press **New** and choose a base. *From the template* is the simplest: every panel is already in place.
   *Atrium*, *Studio* and *Cube* are finished themes you can rework.
2. Click the name in the top line and type your own. REAPER will list the theme under it.

In the middle is the whole REAPER window. On the right are the settings of whatever you click.

## 2. Set the colors

![Switching palettes on the Theme tab: the whole window is repainted](media/palette-en.gif)

1. Open the **Theme** tab and click a palette. Buttons, panels, clips and windows change together.
2. Want the colors of another program? Press **Colors from a screenshot…** and paste a screenshot of it.

## 3. Change the buttons

![Clicking the Mute button, choosing a flat look, dragging the corner radius slider](media/shape-en.gif)

1. Click any button. Its settings open on the **Look** tab.
2. Pick one of the ready looks, or drag **Corner radius** and **Icon size**.
3. All similar buttons follow. To change just this one, press **Only here** first. **All of them** brings it back
   to the common look.

## 4. Right-click

![Right-clicking the automation button, choosing a color, then a star icon from the catalogue](media/quick-en.gif)

1. Right-click any part. The first row is colors, then shape, relief and shadow.
2. **Choose an icon from the catalogue** gives ready icons; **Replace the icon…** takes your own SVG or PNG.
   SVG is better: it stays sharp at 150 and 200 %.

## 5. Move and resize

![Dragging the record arm button to a new place, then pulling the handle of the meter](media/layout-en.gif)

1. Drag a part to a new place. It moves on every track at once.
2. Click a part and pull a square handle to resize it.
3. While dragging, **Shift** keeps a straight line and **Alt** turns snapping off.

A part inside a row changes its order instead: the row itself keeps the gaps.

## 6. Shape the clips

![Clicking a clip, choosing the rounded look, making the corners rounder](media/clips-en.gif)

Click a clip and choose its shape, corner radius, gap and border. If a track has a color of its own, REAPER
paints its clips with it.

## 7. Tune the mixer

![Scrolling to the mixer, turning the meters into LEDs, choosing slim faders](media/mixer-en.gif)

1. Scroll the canvas down to the mixer.
2. Click a meter: segments, scale numbers, colors for quiet, middle and loud.
3. Click a fader and choose a look. Knobs and pan work the same way.

## 8. Toolbar, tabs, piano keys

![Clicking the toolbar, putting a card with round corners behind its buttons, choosing its color](media/windows-en.gif)

1. Click the toolbar between its buttons and press **A picture instead of the color**.
2. **Add a background with round corners** draws a plate; **Own picture** takes your file.
3. Docker tabs, piano keys and scrollbars open the same way: click the spot.

## 9. Turn it on in REAPER

![The Apply in REAPER button, REAPER with the finished theme, the Export button](media/apply-en.gif)

1. Open REAPER and press **Apply in REAPER**. The theme turns on without a restart. **Restore** next to it brings
   the previous theme back.
2. Keep editing and apply again as often as you like.
3. **Export…** saves one `.ReaperThemeZip`. Drop it onto a REAPER window on any computer to install the theme.
4. **Save** keeps the project `.reaforge.json`: open it to change the theme later.

## What next

| I want to… | How |
|---|---|
| find a part quickly | **Ctrl+F**, then type `mute`, `grid`, `clip` |
| make it look like another DAW | Paste a screenshot (**Ctrl+V**) → **Keep as the reference**. It stays above the canvas; **Lay over the canvas** puts it on top of your theme |
| change all icons at once | **Theme** → **Icons**: a ready set, or **Own files…** with names like `mute.svg`, `solo.svg` |
| use my font | **Theme** → **Theme font** → **From a file…** |
| paint panels in the track color | Click an empty spot of a track → **Track color** |
| put the grid under the items | Right-click a clip → **In REAPER itself** → **Grid and clips** |
| hide a button on narrow panels | Select it → **Properties** → **More settings** → **Add a rule**, set the width, untick **Visible** |
| add a part or a picture of my own | **Add** in the list on the left |
| see muted, armed or selected tracks | **View** tab → states |
| make a second theme from this one | **New** → **From the open theme** |

Keys: **Ctrl+Z** / **Ctrl+Y** undo and redo, **Ctrl+S** save, arrows move the selected part, **Ctrl+G** groups
the selected parts into a row.

## If something is wrong

| What you see | What to do |
|---|---|
| *Apply* and *Export…* are greyed out | The reason is written in the window; Ctrl+Z usually helps |
| REAPER is not running or does not answer | Open it, close any question it is asking, press the button again |
| A theme with this name already exists | Rename yours: ReaForge does not touch themes it did not create |
| A part refuses to move freely | It is in a row. Drag it along the row or out of it |
| A change disappears at another size | It went into a rule: the dot next to the property shows which one |
| A setting is missing | Look under **More settings** at the bottom of the tab |
