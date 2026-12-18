Oxidize Amps for Mac (Intel and Apple Silicon)          Italiano: LEGGIMI.txt
=========================================

VST3 plugin and standalone app. Free software under the GPLv3 (LICENSE.txt);
the source is at https://github.com/dbrambilla13/amp-sim

Install
-------
Double-click "Install Oxidize Amps.command". It opens the Terminal and:
- puts the plugin in ~/Library/Audio/Plug-Ins/VST3;
- puts the app in Applications;
- downloads four free cabinet IRs into Music › Oxidize Amps › IR.

If the Mac refuses to open it ("unidentified developer"): open the Terminal, type bash
followed by a space, drag "Install Oxidize Amps.command" into the window and press Return.
Plugin and app are not signed by Apple: the script removes the quarantine flag and signs
them on this Mac, so macOS accepts them. (The script's messages are in Italian.)

In Reaper: Settings › Plug-ins › VST › Re-scan, then FX › "VST3: Oxidize Amps".
The app: allow microphone access the first time, then choose your interface in
"Audio settings".

Update
------
Download the new version from the website and double-click again. Or, in the Terminal:
  bash "/path/to/this/folder/install.sh" --release
downloads and installs the latest published version.
