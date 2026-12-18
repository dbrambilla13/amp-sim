Oxidize Amps for Windows (64-bit)                       Italiano: LEGGIMI.txt
============================

VST3 plugin and standalone app. Free software under the GPLv3 (LICENSE.txt);
the source is at https://github.com/dbrambilla13/amp-sim

Plugin
------
Copy the "Oxidize Amps.vst3" folder (the whole folder) into
  C:\Program Files\Common Files\VST3
(Windows asks for administrator permission). In Reaper: Options › Preferences ›
Plug-ins › VST › Re-scan, then FX › "VST3: Oxidize Amps".

App
---
"Oxidize Amps.exe" runs without installing: put it wherever you like (the Desktop, say).
If Windows shows "Windows protected your PC", click "More info" and then "Run anyway":
it does so because the program is not signed with a certificate.
Choose your interface in "Audio settings". The app uses Windows audio (WASAPI), not ASIO:
if latency is too high, use the plugin in Reaper with your interface's ASIO driver.

Cabinets (IRs)
--------------
Without a cabinet the sound is harsh. Plugin and app read .wav files from the folder
  Music\Oxidize Amps\IR   (%USERPROFILE%\Music\Oxidize Amps\IR)
which they create themselves: the "Folder" button opens it. Put in the IRs you like,
press ↻ and pick the file in the menu. Four suitable free IRs (we may not redistribute
them): https://github.com/fnpngn/IR, folders DYNAX and 0Miscellaneous.

Update
------
Download the new version from the website and replace "Oxidize Amps.vst3" and "Oxidize Amps.exe".
Coming from Amp Sim (the old name)? Delete the "Amp Sim.vst3" folder and "Amp Sim.exe":
saved projects and IRs keep working with Oxidize Amps.
