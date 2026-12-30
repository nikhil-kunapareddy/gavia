<div align="center">

<img src=".github/banner.png" width="100%" alt="A common loon on a misty northern lake at dawn">

# Gavia AI

**Find loons in field photographs. Free, open source, and 100% on your computer.**

*A Product of Humanitarians AI*

[![Download for macOS](https://img.shields.io/badge/macOS-Download-111111?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/nikhil-kunapareddy/gavia/releases/latest)
[![Download for Windows](https://img.shields.io/badge/Windows-Download-111111?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/nikhil-kunapareddy/gavia/releases/latest)
[![Download for Linux](https://img.shields.io/badge/Linux-Download-111111?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/nikhil-kunapareddy/gavia/releases/latest)

[![Build](https://img.shields.io/github/actions/workflow/status/nikhil-kunapareddy/gavia/desktop.yml?branch=main&style=flat-square&color=111111&label=build)](https://github.com/nikhil-kunapareddy/gavia/actions/workflows/desktop.yml)
[![Downloads](https://img.shields.io/github/downloads/nikhil-kunapareddy/gavia/total?style=flat-square&color=111111)](https://github.com/nikhil-kunapareddy/gavia/releases)
[![License: AGPL-3.0](https://img.shields.io/badge/License-AGPL--3.0-111111?style=flat-square)](LICENSE)

</div>

## What is Gavia AI?

Gavia AI is a desktop app for loon research and conservation work. Open a photo, and Gavia AI draws a box around every loon it finds, with a confidence score for each. Keep the results worth keeping and come back to them later.

It is built to support expert judgment, not to replace it. Every result is meant to be reviewed by a person who knows loons.

**Invasive plants too.** The **Model** menu on Check an image switches from loons to Vegnet, which looks for four invasive lake plants (purple loosestrife, common reed, water chestnut and yellow flag iris) and names the species on each box.

Gavia AI does all its work on your own computer. It **works without internet**, it's **free**, and **your photos never leave your machine**.

## How it works

1. **Install Gavia AI** and open it. The detection model comes with the app, so there's nothing else to download.
2. **Choose photos.** Pick one, several, or a zip of them, up to 25 images at a time. JPEG, PNG and WebP all work, including the MPO files many cameras produce, up to 20 MB each.
3. **Review and keep.** Check the boxes, give a thumbs up or down, and save the result to your history. You can also download a copy of the photo with the boxes drawn on it.

**Recordings too.** **Check an audio** listens to a recording (WAV, MP3, FLAC, OGG, M4A, or a video's sound, up to 100 MB) and marks every three-second stretch where a loon calls. Click a call to hear it, or download the whole timeline as a CSV.

## Why people use it

|  | Gavia AI | Uploading to a cloud service |
| --- | --- | --- |
| **Your photos** | Stay on your computer | Sent to someone else's server |
| **In the field** | Works offline | Needs a connection |
| **Cost** | Free | Often per image or per month |
| **Account** | Not needed | Usually required |

- **💻 Runs on an ordinary laptop.** No GPU, no server, a download of about 105 MB with all three models.
- **🎯 Measured.** On the `loonnet_v1` validation photos, Gavia AI finds 88% of labelled loons, and 91% of the boxes it draws are real loons (details below).
- **🗂️ Keeps a record.** The original photo is saved byte-for-byte next to the boxes, exactly as the reviewer saw them.
- **🧭 Honest about uncertainty.** Every box shows a confidence score, so you can see which ones deserve a closer look.

## Download

**[Go to the downloads page](https://github.com/nikhil-kunapareddy/gavia/releases/latest)** and click the file for your computer:

| Your computer | Download this file |
| --- | --- |
| **Mac** with Apple Silicon (M1 or newer) | the file ending in `.dmg` |
| **Windows** 10 or 11 | the file ending in `-setup.exe` |
| **Linux:** Ubuntu, Debian, Mint or Pop!_OS | the file ending in `.deb` |
| **Linux:** Fedora, RHEL or openSUSE | the file ending in `.rpm` |
| **Linux:** any other distribution | the file ending in `.AppImage` |

### Installing

**Mac**
1. Open the `.dmg` file and drag Gavia AI into your Applications folder.
2. The first time, right-click Gavia AI in Applications and choose **Open**, then **Open** again. macOS asks because the app isn't signed with an Apple developer certificate yet. You only need to do this once.

**Windows**
1. Run the `-setup.exe` file.
2. If a blue "Windows protected your PC" box appears, click **More info**, then **Run anyway**. You only need to do this once.

**Linux**
- **`.deb`:** double-click it to install with your software center, or run `sudo apt install ./Gavia*.deb`.
- **`.rpm`:** double-click it, or run `sudo dnf install ./Gavia*.rpm`.
- **`.AppImage`:** make it runnable with `chmod +x Gavia*.AppImage`, then double-click it.

The extra steps on Mac and Windows are there because the app isn't signed by Apple or Microsoft yet.

## Questions

<details>
<summary><b>Does anything get sent over the internet?</b></summary>

Only an update check. When Gavia AI starts, it asks GitHub whether a newer version is out and, if one is, downloads it and offers to restart into it. You can turn this off in **Settings → Updates**. The detector runs on your computer, your photos never leave it, and there's no account and no analytics.

</details>

<details>
<summary><b>How accurate is it?</b></summary>

The current model, Loonet 1.0 (`loon_v1`), is a YOLO11s detector trained on the `loonnet_v1` dataset of common loons. On that dataset's validation split (26 photos, 33 labelled loons) it scores:

| Precision | Recall | AP@0.5 |
| --- | --- | --- |
| 0.906 | 0.879 | 0.891 |

It's an early model trained on a small dataset. Use its confidence scores as a starting point for review, not as the answer. It's trained on common loons only.

The invasive plant model, Vegnet 1.0 (`veg_v1`), is a YOLO26s detector trained on 132 iNaturalist photos. A box marks a stand of one species, not a single plant. On its validation split (28 photos, 32 labelled stands), checked the same way:

| Species | Precision | Recall | AP@0.5 |
| --- | --- | --- | --- |
| Water chestnut | 0.857 | 0.750 | 0.959 |
| Common reed | 0.750 | 0.857 | 0.796 |
| Yellow flag iris | 0.500 | 0.556 | 0.587 |
| Purple loosestrife | 0.500 | 0.500 | 0.536 |
| **Mean** | **0.652** | **0.666** | **0.720** |

Its training and validation boxes were drafted by a model (Grounding DINO) and reviewed by a person rather than drawn by hand, and seven photos per species is very few, so these numbers will move a lot with more data.

To try a retrained model, put its `.onnx` and `.json` files in the `models` folder inside the storage location. It then appears in the **Model** menu.

</details>

<details>
<summary><b>Where are my saved checks kept?</b></summary>

Only on your computer:

| System | Folder |
| --- | --- |
| macOS | `~/Library/Gavia` |
| Windows | `%LOCALAPPDATA%\Gavia` |
| Linux | `~/.local/share/gavia` |

Inside it, `gavia.db` holds the results, `images/` holds your original photos exactly as you opened them, and `thumbs/` holds small previews. You can delete a single check or clear everything from the History screen.

There's also a `tests/` folder of sample photos and recordings to try each feature on: loons, the four invasive plants, and a loon call, plus a few with nothing to find. Its `README.txt` says what each one should show. Gavia AI puts it there once; delete it and it stays deleted.

To keep them somewhere else, such as an external drive, open **Settings → Storage location → Change…**. Gavia AI moves your history to the new folder.

</details>

<details>
<summary><b>Does it work on Intel Macs?</b></summary>

Not yet. The engine that runs the model, ONNX Runtime, doesn't publish a build for Intel Macs, so the Mac download is for Apple Silicon only. If you need an Intel build, please [open an issue](https://github.com/nikhil-kunapareddy/gavia/issues).

</details>

<details>
<summary><b>What about drone photos where birds are tiny?</b></summary>

Gavia AI can split a large photo into overlapping tiles so small birds stay visible to the model. It's off by default because it hurts accuracy on typical photos, where loons are large in the frame: on `loonnet_v1`, precision drops from 0.906 to 0.074 with tiling on. To try it on top-down drone imagery, start Gavia AI with the environment variable `GAVIA_TILING=true`, and measure the result first (see [CONTRIBUTING.md](CONTRIBUTING.md#measure-accuracy)).

</details>

<details>
<summary><b>I used an earlier version. Do I lose my history?</b></summary>

No. Gavia AI keeps saved checks in the same folder and format it always has, so your history is there when you open the new version. That holds across the change of name too: Gavia AI used to be called Gavia, and its folders keep that name. Updating from inside the app replaces the old one. If you install a new download instead, the Windows installer and the Linux `.deb` and `.rpm` remove the old Gavia for you; on a Mac, drag the old Gavia from Applications to the Trash.

</details>

<details>
<summary><b>Something isn't working</b></summary>

Please [open an issue](https://github.com/nikhil-kunapareddy/gavia/issues/new/choose) describing what happened and which computer you're on. Windows and Linux support is new, so reports from those systems help a lot.

</details>

## What's next

Gavia AI is growing from one task into a set of tools for loon habitat work. The required features are:

1. **Common Loon detection** (available now)
2. **Common Loon counting** (per-photo counts now; survey totals and CSV export next)
3. **Acoustic Common Loon call classifier**
4. **Shoreline/wetland change detection**
5. **Underwater habitat structure classifier**
6. **Invasive vegetation classifier** (four lake plants in photos now)

The **[roadmap](ROADMAP.md)** has the status of each and what it needs, plus signed installers and the rest.

## Help build Gavia AI

Everyone is welcome, and you don't have to write code. Bug reports, labelled photos, ideas and design feedback all help.

| If you know… | You could work on… |
| --- | --- |
| **React and TypeScript** | The screens: checking, reviewing, history |
| **Rust**, or want to learn it | Image decoding, the detector, storage, and Windows and Linux support |
| **Computer vision** | Training and evaluating better models |
| **Loons** | Labelling photos and telling us where the model gets it wrong |

Start with the **[contributing guide](CONTRIBUTING.md)**. It explains how to set up your computer, run and test Gavia AI, and send your first change.

## Licence

AGPL-3.0. The photo models are derived from Ultralytics YOLO11 and YOLO26, which are AGPL-3.0, and that obligation carries to anything distributed with these weights. See [LICENSE](LICENSE).

The loon call model contains [BirdNET 2.4](https://github.com/birdnet-team/BirdNET-Analyzer), which is licensed [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/) by the K. Lisa Yang Center for Conservation Bioacoustics, so it may be used for non-commercial purposes only. Its provenance and licence are in `desktop/src-tauri/resources/calls/looncall_v1.json`.

---

<div align="center">

**If Gavia AI helps your fieldwork, a star helps other researchers find it.**

</div>
