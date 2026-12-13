<h1 align="center">Uad Neve 1073 Preamp Eq - Analog Preamp and EQ Plugin on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-6f42c1?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Uad Neve 1073 Preamp Eq - 1073 preamp emulation, Neve EQ plugin, mic preamp VST, Windows audio plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Uad Neve 1073 Preamp Eq on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Quick Setup for Windows</h2>

<p align="center">
  <a href="https://joan-avci616.github.io/uad-neve-1073-preamp-eq/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Uad Neve 1073 Preamp Eq

Uad Neve 1073 Preamp Eq is a Windows plugin from Universal Audio that models the classic Neve 1073 microphone preamp and three-band equalizer. It runs inside a DAW host and is used on tracked sessions for both recording and mixing duties.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Intel Core i3 or AMD equivalent | Intel Core i5 / Ryzen 5 or faster |
| RAM | 8 GB | 16 GB |
| Network | Internet connection for activation | Wired connection for license sync |
| Storage | 2 GB free disk space | SSD with 5 GB free |
| Host | VST3 or AAX compatible DAW | 64-bit DAW with low-latency buffer support |

## Recipes

### Recipe 1: Insert the plugin on a vocal track

Load the 1073 on a recorded vocal to add preamp color and EQ shaping.

1. Open your mix session in the DAW and select the vocal track.
2. Open the insert slot menu and choose Universal Audio then Uad Neve 1073 Preamp Eq.
3. Confirm the plugin window opens and the input meter responds to playback.
4. Save the session so the insert state is retained.

**Gotcha:** If the insert list is empty, rescan plugins in the DAW after the UA installer finishes.

### Recipe 2: Drive the preamp section for saturation

Push the input gain to get audible transformer color without clipping the output.

1. Set the preamp gain knob to the default unity position and play the source.
2. Raise input gain in small steps while watching the output meter.
3. Trim output level with the output knob to match bypassed loudness.
4. A/B against bypass to confirm the added coloration.

**Gotcha:** High input gain on already loud tracks will clip the modeled stage, so trim the source first.

### Recipe 3: Shape a kick drum with the low band

Use the low frequency shelf to add weight or tighten the kick.

1. Insert the plugin on the kick track and open the EQ section.
2. Set the low band frequency to roughly 60 to 100 Hz.
3. Boost or cut in small increments while the full mix plays.
4. Switch the low band between shelf and peak modes and compare.

**Gotcha:** The low band interacts with the high-pass filter, so engage the HPF before finalizing the boost.

### Recipe 4: Use the high-pass filter on backing vocals

Clean up rumble and proximity buildup on stacked vocal layers.

1. Insert the plugin on each backing vocal track.
2. Engage the high-pass filter button on the EQ panel.
3. Sweep the HPF frequency up until the low mud disappears.
4. Compare against the lead vocal to keep the stack cohesive.

**Gotcha:** Setting the HPF too high thins the harmony, so stop once the body starts to drop out.

### Recipe 5: Mid band cut on a harsh guitar

Tame a biting electric guitar with a narrow mid frequency cut.

1. Open the plugin on the guitar bus or track insert.
2. Set the mid band to peak mode and pick a frequency near the harshness.
3. Apply a moderate cut and sweep the frequency to find the worst spot.
4. Reduce the cut amount once the tone smooths out.
​
**Gotcha:** A very narrow high-Q cut can sound hollow, so widen Q slightly after locating the frequency.
​
### Recipe 6: Save a channel strip preset

Store a repeatable preamp and EQ setting for future sessions.

1. Dial in your preamp gain, EQ bands, and filter settings.
2. Open the plugin preset menu and choose Save Preset.
3. Name the preset after the source, such as Lead Vox Bright.
4. Reload the preset from the menu in a new session to confirm it recalls.

**Gotcha:** Presets store parameter values only, not DAW routing, so re-check the insert chain after loading.

## FAQ

### Does the preamp section affect the signal even with EQ flat?

Yes. The modeled input and output transformers add gain staging and coloration whenever the plugin is active, even with all EQ bands at zero.

### Can I run multiple instances across a large mix?

Yes, but each instance uses CPU. Freeze or bounce tracks with heavy instance counts if playback starts to glitch.

### Does the plugin require a UA audio interface?

No. The plugin runs natively on Windows inside a compatible VST3 or AAX host without UA hardware.
​
### Why does the plugin show a demo or expired license message?

The UA license has not been activated or has lapsed. Sign in through UA Connect and refresh the license to restore full operation.

## Notes
​
Uad Neve 1073 Preamp Eq is a Universal Audio product. Neve is a trademark of its respective owner. This page provides usage guidance for the Windows plugin and is not affiliated with or endorsed by Universal Audio.

<!-- m:f96d527310 -->

