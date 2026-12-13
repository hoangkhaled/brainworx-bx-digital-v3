<h1 align="center">Brainworx Bx Digital V3 - Mid/Side Mastering EQ on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ea580c?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Brainworx Bx Digital V3 - mastering EQ, mid/side processing, dynamic EQ bands, stereo width</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Brainworx Bx Digital V3 on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://hoangkhaled.github.io/brainworx-bx-digital-v3/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Brainworx Bx Digital V3

Brainworx Bx Digital V3 is a mastering equalizer plugin from Brainworx, distributed natively for Windows as a VST2, VST3, or AAX plugin. It combines mid/side EQ bands, dynamic band triggering, and stereo width control in one interface built for mix and mastering work.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel or AMD dual-core, SSE2 | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | Any DirectX 9 capable display adapter | 1920x1080 display or higher |
| Storage | 200 MB free disk space | 500 MB free disk space |
| Host | VST2, VST3, or AAX 64-bit host | VST3 host with sidechain support |

## Recipes

### Recipe 1: Widen a bus without breaking mono

Add stereo width on a group bus while keeping the center intact.

1. Insert Bx Digital V3 on the bus and open the Stereo Width section.
2. Set the width control to roughly 115 to 125 percent and enable the Mono Maker.
3. Set Mono Maker frequency between 100 and 150 Hz so lows stay centered.
4. A/B against bypass and check the mono fold-down in your host's meter.

**Gotcha:** Too much width above 130 percent smears transients, and Mono Maker only folds the low band, so check full-band mono compatibility separately.

### Recipe 2: Tame a harsh 3 kHz peak with a dynamic band

Control an intermittent resonance on a vocal or mix bus.
​
1. Pick the EQ band and set its frequency to the harsh peak, around 3 kHz.
2. Switch that band to Dynamic mode and set the threshold so it engages only on the loudest phrases.
3. Set attack fast and release around 100 to 200 ms, then set range to a few dB of reduction.
4. Sweep the band frequency slightly while listening to confirm you are catching the right spot.

**Gotcha:** A dynamic band with too low a threshold acts like a static cut and dulls the whole track, so raise the threshold until it triggers on peaks only.

### Recipe 3: Apply different EQ to mid and side channels

Shape the center and the sides independently on a master.

1. Switch the plugin display to M/S mode using the mid/side toggle.
2. Select the mid channel and cut mud around 250 to 400 Hz if the center is cloudy.
3. Select the side channel and gently boost air above 10 kHz for openness.
4. Compare against stereo mode to make sure the image still holds.

**Gotcha:** Side-channel boosts get phase-sensitive near the crossover with Mono Maker, so keep side EQ moves modest below 200 Hz.

### Recipe 4: Automate a dynamic band from the host

Ride a dynamic EQ band over a section change.

1. Open the host's plugin parameter list and locate the dynamic band threshold.
2. Assign the threshold to a host automation lane.
3. Draw a curve that relaxes the threshold during the quiet verse and tightens it in the chorus.
4. Save the session so the automation is recalled with the project.

**Gotcha:** Some hosts expose the threshold only as a normalized 0 to 1 value, so write automation while watching the plugin meter rather than guessing numbers.

### Recipe 5: Save and recall a mastering preset

Store a channel-strip style setting for repeated sessions.

1. Dial in your EQ, dynamic band, and width settings on a reference track.
2. Click the preset menu in the plugin header and choose Save As.
3. Name the preset and store it in the default Bx Digital V3 preset folder.
4. In a new session, load the preset from the same menu before touching controls.
​
**Gotcha:** Presets saved in a custom folder outside the default path will not appear in the plugin menu until you point the preset browser at it.

### Recipe 6: Match loudness before judging EQ moves

Make an honest A/B during mastering.

1. Note the plugin's output gain and set it so bypass and active levels match.
2. Use a loudness meter after the plugin to confirm the two states read the same.
3. Toggle bypass repeatedly on a looped section.
4. Adjust gain trim only after you have decided the EQ move is right.

**Gotcha:** Dynamic bands change level as they engage, so match gain on the loudest passage, not the average, or the comparison will flatter the processed version.

## FAQ

### Does Bx Digital V3 run as VST3 on Windows?

Yes, the Windows build installs VST2, VST3, and AAX 64-bit versions, and the VST3 target is the usual choice for current hosts.

### Can I use the dynamic bands and mid/side mode at the same time?

Yes. Dynamic triggering works per band, and each band can be placed on the mid or side channel when M/S mode is active.

### What does Mono Maker actually do?
​
It sums frequencies below the set cutoff to mono, which keeps bass and kick centered while the rest of the spectrum keeps its width.

### Where does the plugin store presets on Windows?

Presets live in the Brainworx preset directory created during install, and the plugin's preset menu reads from that folder first.

## Notes

Brainworx and Bx Digital are trademarks of Brainworx Music and Media GmbH. Windows is a trademark of Microsoft Corporation. Plugin format support and host behavior depend on the DAW in use.

<!-- m:46459bd1f6 -->

