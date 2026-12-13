<h1 align="center">Goodhertz Trem Control - Vintage Tremolo Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-7c3aed?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Goodhertz Trem Control - tremolo plugin, tempo sync, waveform shaping, guitar tone, mix bus modulation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Goodhertz Trem Control on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Windows 10/11 Setup Guide</h2>

<p align="center">
  <a href="https://rainsouthpixel19.github.io/goodhertz-trem-control/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Goodhertz Trem Control

Goodhertz Trem Control is a Windows audio plugin from Goodhertz that models vintage tremolo circuits. It targets guitar tracking and mix bus modulation, combining tempo sync with waveform shaping controls in a single VST3 and AAX plugin.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | Not required | Not required |
| Storage | 300 MB free | 500 MB free |
| Host | VST3 or AAX 64-bit DAW | VST3 host with tempo sync support |

## Recipes

### Recipe 1: Sync tremolo to your project tempo

Lock the tremolo rate to the session clock instead of dialing a free value.

1. Insert Trem Control on a guitar track and open the plugin window.
2. Click the Sync button so the Rate knob switches to note divisions.
3. Pick a division such as 1/8 or 1/16 from the Rate selector.
4. Start playback and confirm the tremolo pulses line up with the click.

**Gotcha:** If your DAW does not send tempo over VST3, Sync stays greyed out and you must set Rate manually.

### Recipe 2: Shape a square-wave chop for stutter effects

Turn the smooth sine tremolo into a hard rhythmic gate.

1. Set the Shape control fully clockwise toward square.
2. Lower Depth slightly so the gate does not fully mute the signal.
3. Adjust Rate to a 1/16 division for a rhythmic chop.
4. Fine-tune Smooth to remove clicks at the gate edges.

**Gotcha:** A full square shape at 100 percent depth can produce audible clicks on fast rates, so back off Smooth first.

### Recipe 3: Save a custom preset for a mix bus

Store your tremolo settings so the same movement recalls on other sessions.

1. Dial in rate, depth, and shape on the mix bus instance.
2. Click the preset menu and choose Save As.
3. Name the preset and confirm it writes to the user preset folder.
4. Reload it on a new track to verify the settings recall exactly.

**Gotcha:** Presets store relative tempo divisions, not absolute BPM, so a saved 1/8 rate follows whatever tempo the new session uses.

### Recipe 4: Automate depth for a swelling tremolo intro

Ramp the tremolo in gradually instead of switching it on at full depth.

1. Enable host automation for the Depth parameter in your DAW.
2. Draw a ramp from 0 percent at bar one to 100 percent by bar eight.
3. Set the base rate and shape before drawing the curve.
4. Loop the section and check the swell feels gradual.

**Gotcha:** Host automation overrides the plugin knob, so moving Depth by hand afterward will snap back on the next playback pass.

### Recipe 5: Match a vintage amp tremolo character

Recreate the bias-modulated pulse of an old combo amp.

1. Choose a sine shape and a rate around 3 to 5 Hz.
2. Set Depth near 60 percent to keep the signal audible between pulses.
3. Add a small amount of Smooth to soften the trough.
4. A/B against a reference recording and nudge Rate until the pulse matches.

**Gotcha:** Very low rates combined with high depth can read as volume drop rather than tremolo on sustained pads.
​
### Recipe 6: Freeze a tremolo rate for a live set

Keep the tremolo speed fixed when the band does not play to a click.
​
1. Turn Sync off and set Rate manually by ear.
2. Note the displayed rate value on the plugin face.
3. Save it as a preset named for that song.
4. Recall the preset at soundcheck rather than re-dialing on stage.

**Gotcha:** Without Sync, any tempo drift in the band means the tremolo will slowly phase against the groove.

## FAQ

### Does Trem Control run as VST3 in Reaper and Ableton on Windows?

Yes, the Windows build installs a 64-bit VST3 that both hosts scan from their standard plugin folders after a rescan.
​
### Can I run two instances with different rates on the same track?

Yes, insert two instances in series or on separate buses, each with its own rate, shape, and depth settings.

### Why does the Rate knob show note values instead of Hz?

That happens when Sync is enabled. Disable Sync to return the Rate knob to a continuous frequency readout.

### Where are user presets stored on Windows?

Presets save to the Goodhertz folder inside your user Documents directory, and the preset menu opens that location directly.

## Notes

Goodhertz Trem Control is a product of Goodhertz, Inc. Windows, VST3, and AAX are trademarks of their respective owners. This page describes the plugin's operation and does not redistribute any Goodhertz software.

<!-- m:71c3e936e0 -->
