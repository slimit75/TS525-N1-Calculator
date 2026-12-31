# TorqueSim 525 N1 Calculator
This is an attempt to recreate a Safe Flight N1 computer for TorqueSim's Citation 525. There are similar scripts out
there that already accomplish this, but they are limited to 2D windows. The goal is to recreate this for the 3D panel.

![Photo of the panel taken from an ebay listing](https://i.ebayimg.com/images/g/4gMAAeSwlfxpM0Yh/s-l1600.jpg)
<br>[Original image source](https://www.ebay.com/itm/267507556178)

The current plan is to do this by using a plugin to instance an object onto the aircraft panel. While this apparently
doesn't support manipulators, the current idea is to hijack the existing manipulators for the window this installation
usually replaces.

## Acknowledgements
All of the N1 data in the `/data` folder is derived from the community-made TorqueSim 525 Performance Manual. To download the original document and view a list of contributors, check out their forum download here: [forums.x-pilot.com/files/file/1613-torquesim-cessna-citation-525-performance-manual/](https://forums.x-pilot.com/files/file/1613-torquesim-cessna-citation-525-performance-manual/)

## AI Policy
Contributions made by (or with the assistance of) AI generation tools are strongly discouraged and may be flat out
rejected.