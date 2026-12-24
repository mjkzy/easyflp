# easyFLP

a `.flp` viewer & backport utility for 🥭 version `20.0.5` *(2018)*

this is a **work in progress** project and may have bugs. if you have any problems, feel free to open a issue with your .flp/.zip attached to help me debug it ^_^

## install

download `easyflp-setup.exe` from the [Latest Belease](https://github.com/mjkzy/easyflp/releases/tag/latest). run it, and easyflp will be openable from the start menu.

## how to use

1. open easyflp from the start menu
2. drop a `.flp`, `.fst` preset or a `.zip` project onto the window
3. pick the target version (**v10**, **v20**, **v21**, **v24**) and click **convert**
4. every mixer track with effects is saved as a `.fst` mixer preset, in the folder `<name>_easy_presets`. **export .fst** saves them in the project's own version, to `<name>_presets`
5. malicious .flp data will show a **clean** button to write a safe copy in the same version (conversion cleans it too)

the converted file is written next to the input project as `<name>_easy.flp` (same for .flp/.zip)

<p align="center">
  <img src=".github/gui.png" alt="the gui information viewer with a loaded project" width="80%">
</p>

## build

1. install Rust from https://rustup.rs, then run `git submodule update --init` (the UI kit `mike-ui` is a submodule)
2. run `build.bat` or `build_and_run.bat` on windows, `build.sh` or `build_and_run.sh` on linux, or `cargo build --release` on mac.

## cli

`easyflp-cli.exe` is the command line tool easyFLP GUI wraps. the installer includes it and can add it to PATH. usage:

```
easyflp-cli info <file.flp|file.fst|file.zip>     print project information
easyflp-cli convert <file.flp|file.fst|file.zip>  write <name>_easy (v20.0.5) next to the input
easyflp-cli convert --fl24 <file>                 write <name>_easy24 (v24.2.2) from a v25/v26 save
easyflp-cli convert --fl21 <file>                 write <name>_easy21 (v21.2.3) from a v24/v25/v26 save
easyflp-cli convert --fl10 <file>                 write <name>_easy10 (v10.0.9), experimental
easyflp-cli presets <file>                        write a .fst for each mixer track with effects
easyflp-cli clean <file>                          write <name>_clean with hostile bitmaps removed
easyflp-cli gui [file]                            launch the graphical app (easyflp)
```

<p align="center">
  <img src=".github/cli.png" alt="easyflp-cli info output in a terminal" width="50%">
</p>

## how it works

the converter rewrites the event stream to the byte-verified *20.0.5* profile. it runs in two stages: the *20.8* transform first, then the *20.8* to *20.0.5* post-pass. it does not touch note data or sample references. it changes a plugin state only when the older version cannot read the newer one. see [FORMAT.md](FORMAT.md) for the full transform tables and their research.

tldr:
- rewrites the version to `20.0.5.681` specifically
- convert *25* channel routing (`0x68`) to the *20* form (`0x16`)
- rewrites playlist clip records to the *20* layout
- fills the mixer up to 127 tracks, because *25* and later save only the tracks that exist
- truncates lane and channel records to the *20.0.5* lengths and drops the wrapper host chunk

the v24 and v21 targets run the same transform with their own layout: 60-byte clips with native fades, the stretch time type, lane length and wrapper state version of the target. a post-pass rewrites the plugin states that changed (the "Native plugin states" table in [FORMAT.md](FORMAT.md) lists them) and drops effects the target does not ship.

the v10 profile runs the *20.8* transform first, then rewrites the stream into the *10.0.9* layout: ANSI strings, the 105-strip mixer with its four send buses, 32-byte clips on lanes `99 - track`, 8 effect slots, and FL 10's wrapper/native plugin state versions. the legacy fruity effects (blood overdrive, reeverb, phaser, chorus, balance) are re-wrapped as the VST DLLs FL 10 ships. see [FORMAT.md](FORMAT.md) for the table.

## contributing

the best way is to differentiate two `.flp` files by first creating one in version *20.0.5* of the program or earlier, and then opening that **same project** in version *25* or newer of the program (or your version of choice). doing this and saving both projects as `.flp` will allow you to do research of both files. 

if you are using AI to assist you, or a AI agent doing this yourself, read the **AGENTS.md** file on how to contribute to the reverse engineering more in depth with context. opcodes may need more research in the future in order to show more information or convert stuff properly backwards if you see any bugs/problems.

## disclaimer

easyFLP is an independent project. It is not affiliated with, associated with, authorized by, endorsed by, or in any way officially connected with Image-Line Software NV or any of its subsidiaries, affiliates, or products. All names, marks, and logos are trademarks or registered trademarks of their respective owners. Such names are used herein solely to identify file format compatibility, and such use does not imply any affiliation or endorsement.

easyFLP is **not a modification** and shall not be construed as one. It does not alter, patch, inject into, or otherwise interfere with any software. easyFLP is a standalone application that operates independently and acts solely on project files that the user supplies.

easyFLP is provided "as is" and "as available", without warranty of any kind, express or implied, including but not limited to the warranties of merchantability, fitness for a particular purpose, and non-infringement. The file format support of easyFLP is derived from independent reverse engineering and not from any official specification. No representation is made that any converted file will load, function, or retain its content as intended.

To the maximum extent permitted by applicable law, in no event shall the authors, contributors, or copyright holders of easyFLP be liable for any claim, damages, or other liability, whether in an action of contract, tort, or otherwise, arising from, out of, or in connection with easyFLP or the use of or other dealings in easyFLP. This includes, without limitation, any loss of data, loss of work, corruption of project files, or any direct, indirect, incidental, special, consequential, or exemplary damages. The user assumes all risk associated with the use of easyFLP and is solely responsible for maintaining backups of all project files.

easyFLP addresses security where security is applicable. Files written by easyFLP are examined for known security issues, and any such issues identified are remediated and sanitized. These measures apply only to issues known at the time of release and do not constitute a guarantee that any file is safe or free of malicious content. The user remains solely responsible for verifying the origin and trustworthiness of any project file before opening it.
