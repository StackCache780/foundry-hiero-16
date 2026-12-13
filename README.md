<h1 align="center">Foundry Hiero 16 - Node-Based VFX and Finishing for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-6366f1?style=flat" alt="Version 2026"></p>
​
<p align="center"><i>Foundry Hiero 16 - node compositing, timeline VFX, 3D tracking, EXR workflow</i></p>

<p align="center"><img src="./assets/cover.png" alt="Foundry Hiero 16 on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Open Install Guide</h2>

<p align="center">
  <a href="https://stackcache780.github.io/foundry-hiero-16/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds
​
* Foundry Hiero 16 is node-based compositing and VFX software built around timeline work and multi-channel EXR finishing.
* Day one you import a shot, layer tracking and compositing nodes, then export through the timeline.
* After you press Render, the shot is written to your output folder with tracking and grade baked in.

## First 3 clicks

1. Click File > New Project, then pick your workspace folder and frame rate in the dialog.
2. Drag your EXR or movie clip into the timeline, then click the Node Graph tab to start building.
3. Click the Tracker node, press Track Forward to solve motion, then hit Render in the toolbar.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New project |
| Ctrl+S | Save project |
| Ctrl+O | Open project |
| Space | Play or pause timeline |
| Left / Right Arrow | Step one frame back or forward |
| I / O | Set in point or out point |
| T | Add a Tracker node |
| G | Add a Grade node |
| M | Add a Merge node |
| F5 | Render current shot |

## Next steps

* **Customize the output folder** - Point the project render path at your fast drive and set per-shot subfolders.
* **Split timeline and comp work** - Send a clip from the timeline into the compositing graph to keep tracking separate from grade.
* **Try multi-channel EXR export** - Enable channel packing so passes stay grouped on write.

## FAQ

### How do tracking nodes interact with the timeline in Hiero 16?
Tracker nodes read the timeline's current clip, so moving the playhead and pressing Track Forward updates the solve for that shot directly.

### Can I keep a grade live across multiple shots?
Yes, build a Grade node once and copy it onto other clips in the timeline; changes propagate to every instance sharing that node.

### What happens if my EXR write takes too long?
Render progress and any failed passes show in the render queue log, and you can stop or resume the queue without losing earlier frames.
​
## Notes

Foundry Hiero is a trademark of Foundry Visionmongers Ltd. This page is an independent quick-start reference and is not affiliated with or endorsed by Foundry.

<!-- m:27acaeb8f4 -->
