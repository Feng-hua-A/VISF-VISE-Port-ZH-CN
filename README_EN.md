<p align="center">
  <img src="docs/images/logo-round.png" alt="VISF (VISE Compatible)" width="480">
</p>

> **18+ ONLY.** This mod contains explicit sexual content between fictional adults. Do not download it, use it or share it if you are under 18, or where such content is not allowed.

# VISF-VISE-Port 1.2.0（简体中文完整汉化版 / Simplified Chinese Fork）

> 🇨🇳 **中文用户请直接阅读：[简体中文说明与安装指南 (README_ZH.md)](./README_ZH.md)**  
> 📥 编译好的 `visf.dll` 请前往本仓库 **Releases** 下载 `VISF-VISE-Port-v1.2.0-ZH-CN.zip`（覆盖至 `VODKA\mods\visf.dll`）。  
> 🔗 上游原版项目：[froudump/VISF-VISE-Port](https://git.gtahub.st/froudump/VISF-VISE-Port)（GPL-3.0-or-later）

An unofficial fork of **[VISF (VI Sex Framework)](https://github.com/fxceless/VISF)** by fxceless, based on version [`v0.1.25-wip`](https://github.com/fxceless/VISF/tree/v0.1.25-wip) (commit `0cc2b84e7786a29900968e08cdf11bfa5c71e434`). It makes VISF start and work next to VISE and Custom Radio, and adds some optional features.

It is not made, checked or supported by the author of VISF. Please do not report problems with this fork there.

The mod only accepts adult characters: a check on the game's own data runs before every interaction and scene, and it has no switch.

- What changed: [CHANGES.md](CHANGES.md)
- Whose work this is: [CREDITS.md](CREDITS.md)
- License: [GPL-3.0-or-later](LICENSE) for the code. The pictures and the animations have their own notes in [CREDITS.md](CREDITS.md).

## What's new in 1.1.0

Everything here is new since 1.0.0.

**People and phone**

- **Strangers in Contacts.** The women Jason meets are in the game's own Contacts, with their photo, and can be removed there. On by default.
- **Contacts who write to you.** Every one or two days of the game, one of them asks if you are free.
- **Messages on the phone.** Clients and dates write to the phone with their picture, and everything else is a small line. No more big messages at the top. Needs VISE. The picture of a message is kept until the game has finished drawing it, because letting go of it too early could close the game.
- **New Fappages page**, with a photo and the price of each person. On by default, needs VISE. `intimacy.fappages_page = 0` in `mods.ini` brings back the old one.
- **New questions.** The sentence is at the bottom of the screen, the answers float next to the person, and hearts show her interest.
- **Lucia and Jason.** When you aim at the other one from close by, on foot, the options appear, also when somebody else follows you. With just the two of you, they are also there in a parked car. Not during a mission or with a client who pays.
- **Mandy** is a companion like any other. She has her options after her mission Pipework, without the question that stopped it, and the setting "Mandy Phone Contact" is gone.
- Sharper photos of the men in Pester.

**Companions and scenes**

- **Two companions at once and three-person scenes (experimental).** Off by default: turn on **Three-Person Scenes (Experimental)** in the Scenes tab, or `intimacy.enable_trio = 1`. See [Three-person scenes](#three-person-scenes-experimental).
- **Ten more animation packs:** there are now 25 packs with 196 positions, from 15 and 142. Not all of them can be chosen yet; see [The animations and pictures](#the-animations-and-pictures).
- **Fluid Effect** is on by default. Turn it off in Scenes > Bodies. Hold **U** during a scene to emit from the animated male tip. Reassign it in Keybinds. Requires VISE for drawing. Ground and wall impacts create secondary splashes. Up to 36 puddles can accumulate, then dry over five seconds after the last impact. The scene floor is the fallback when a surface probe is unavailable.
- **Missions.** Nobody can be invited during a mission, and whoever you invited or met leaves when one begins.
- **Clothes** are safe from other mods that dress people, such as Protagonist Swap.
- Twerk from the list of options, and after a scene in a street client's car Lucia sits up and gets out.

**Settings**

- VISF Settings has six tabs. Fixed: five settings went back to the default after a restart.
- F12 is in the list of keys for Quick Start. The default is still F8.

**Coming from 1.0.0, copy the `intimacy` folder too, not only `visf.dll`.** See [Updating from 1.0.0](#updating-from-100).

More detail is in [CHANGES.md](CHANGES.md).

## Features

**(fork)** marks what this fork adds or changes. Everything else comes from the original VISF by fxceless, and not all of it was tested here. Some options are off until you use the included `mods.ini`; see [Settings](#settings-modsini).

### People and phone

- Meet people: as Jason, flirt on the street and in clubs, and invite them home. How often they say no can be changed.
- Pester, a dating app, for Jason and for Lucia.
- Fappages: Jason hires escorts. Lucia takes paying clients, or hires escorts herself.
- Mandy as a contact for Jason after her mission Pipework, and contacts of the story for Lucia, with WhatUp! messages.
- Jason and Lucia together, with their own options.
- Strangers: the women Jason meets are saved as contacts with a portrait. In the game's own Contacts, with "Remove" and "Delete All" **(fork)**.
- Options on the person you aim at, with keyboard or controller **(fork)**.
- Questions with floating answers, and hearts in the flirt chat **(fork)**.
- The person stands still during the talk, and people met on the street follow you with direct orders **(fork)**.
- Contacts who write first **(fork)**.
- Messages as phone notices with a round picture, and small lines for payments and everything else **(fork)**.
- New page for Fappages **(fork)**.
- Pester pictures and app icons through VISE, and sharper photos of the men from your own copy of the game **(fork)**.
- Up to two companions at once, with three-person scenes turned on **(fork, experimental)**.

### Jobs

- Strip club: work at The Jack of Hearts as Lucia, with pole dances, tips and private dances.
- Pole dance and street twerk.
- Street clients, who stop by car, and Fappages clients at the apartment.
- Twerk from the list of options when you hold aim **(fork)**.
- Fappages clients who write twice in a day of the game **(fork)**.
- After a scene in a street client's car, both sit in it again and Lucia gets out **(fork)**.

### Scenes and places

- Paired scenes for Jason and Lucia, together or with other adults, with smooth transitions and adjustable speed.
- 25 animation packs with 196 positions: 15 packs and 142 positions of VISF `v0.1.25-wip`, and ten packs and 54 positions added in this fork.
- Beds, couches, chairs, tables, counters, walls and open ground, and parked cars: front seat, back seat, hood, trunk, side and the bed of a truck.
- Move, rotate and adjust the scene while it plays.
- Body physics, facial expressions and voices.
- Automatic undress in levels. Outfits come back when the scene ends; hair and head too **(fork)**.
- Clothes safe from other mods that dress people **(fork)**.
- Health and special ability filled after a scene of 10 seconds or more **(fork)**.
- Three-person scenes on clear ground or on a bed **(fork, experimental, off by default)**.
- **Fluid Effect** is on by default. Turn it off in Scenes > Bodies. Hold **U** during a scene to emit from the animated male tip. Reassign it in Keybinds. Requires VISE for drawing. Ground and wall impacts create secondary splashes. Up to 36 puddles can accumulate, then dry over five seconds after the last impact. The scene floor is the fallback when a surface probe is unavailable.

### Cameras and controls

- Five cameras: free orbit, first person of each one, close-up and the game camera.
- Keyboard and controller, with vibration, DualSense haptics over USB and adaptive triggers.
- Keys you can change, with presets for keyboards without numpad and for VODKA.
- The right stick turns the camera in the game camera too **(fork)**.
- The controls on screen during a scene: a panel, or three rows, with your own keys or buttons **(fork)**.

### Compatibility

- Starts and works next to VISE, Custom Radio and other mods that use the same function of the game **(fork)**.
- Its phone apps are registered in the phone pages of VISE **(fork)**.
- During a mission nobody can be invited, and whoever you invited or met leaves when one begins **(fork)**.
- The mods it was played with are in [Mods Compatible (Tested)](#mods-compatible-tested).

### Settings

- **VISF Settings** in the pause menu, with six tabs and a help text for each option **(fork)**. The original has its own settings page, without the tabs.
- `mods.ini` ready to use. When the mod saves, only the lines you changed are written **(fork)**.
- A check for adults only, always on and with no switch **(fork)**.

## Screenshots

The game is in Spanish in these pictures; the texts of the mod are in English. The pink frame marks what the mod adds. The other rows (SALUDAR, MOLESTAR, APACIGUAR, PROVOCAR, PASAR EL RATO, HABLAR) are the game's own. The titles and frames were added to the pictures afterwards. The pictures of Lucia and Fappages have none.

| Someone you meet | Someone who is with you |
|---|---|
| ![The player in front of a woman in a parking lot. The framed options are Bold Invite Home on C and Smooth Flirt on E.](docs/images/focus-stranger.jpg) | ![The player with a companion. The framed options are Have Sex (Her Outfit) on C, Have Sex (Nude) on E and Send Home (hold) on Shift.](docs/images/focus-companion.jpg) |
| Hold aim with empty hands: **E** Smooth Flirt, **C** Bold Invite Home. | **E** or **C** to choose, hold **Shift** for one second to send her home. |

| Next to a parked car | In a parked car |
|---|---|
| ![The player and a companion beside a blue car. The framed options end in Car Side, and Send Home (hold) is on Shift.](docs/images/focus-car-side.jpg) | ![The player and a companion sitting in a parked car. The framed options are Use Front Seat on X and Use Backseat on R.](docs/images/car-seats.jpg) |
| The same options, for the spot beside you. | **X** front seat, **R** back seat. |

The car picture shows the original's prompts. With `intimacy.focus_direct`, which the included `mods.ini` turns on, they say "(hold)" and you hold the key for 3 seconds.

| Lucia | Fappages |
|---|---|
| ![Jason in front of Lucia, indoors. The options are Have Sex (Her Outfit) on C and Have Sex (Nude) on E, above the game's own rows.](docs/images/focus-lucia.jpg) | ![The new Fappages page on the phone in the player's hand: a large photo at the top and three people below, each with a club and a price. The first one is chosen.](docs/images/fappages.jpg) |
| **C** or **E** to choose. You do not have to hang out first. | Press once to choose, again to text. |

![VISF Settings on the General tab: six tabs at the top, a list of options on the left and the help text of the selected one on the right.](docs/images/settings.jpg)

**Pause > VISF Settings**: keys and options, with a help text for each one, in six tabs. The pictures show one player's own settings and keys, not the defaults.

| Tab | What is there |
|---|---|
| General | The whole mod on or off, this page, vibration and DualSense. |
| Dates | Flirting, the options when you aim at someone, at home, and the people who follow you. |
| Jobs | Dancing, street clients, the strip club and Fappages. |
| Phone | Strangers, the messages and the contacts who write to you, the Pester pictures, and deleting the Strangers contacts. |
| Scenes | Animations, bodies, camera, what is on screen, and what happens after a scene. |
| Keybinds | Every key. **Show** at the top changes between the keys of the keyboard and those of the controller. |

<details>
<summary>Pictures of the other five tabs</summary>

**Dates**

![The Dates tab: Club & Street Flirting, Rejection Chance, She Stands Still, Street Dates Follow You, Text Size and Show Options.](docs/images/settings-dates.jpg)

**Jobs**

![The Jobs tab: Pole Dance & Street Twerk, Street Clients, Strip Club Job and Fappages.](docs/images/settings-jobs.jpg)

**Phone**

![The Phone tab: Strangers, Messages As Phone Notices, Contacts Write To You, Pester Photos & App Icons and Sharper Photos Of The Men, all on.](docs/images/settings-phone.jpg)

**Scenes**


**Keybinds**

![The Keybinds tab: Show, Preset, First Option, Second Option and Send Home (Hold), each with its key.](docs/images/settings-keybinds.jpg)

</details>

The first three pictures and the one of Lucia need `intimacy.focus_prompts` and `intimacy.focus_direct`, which the included `mods.ini` turns on; see [Installation](#installation).

## What you need

| | |
|---|---|
| Game version | 1.0.2.1. The addresses in the code are for that version only. |
| [VODKA](https://github.com/skuza-oss/vodka) | Needed. |
| [VISE](https://github.com/letilav0/VISE) | Recommended. Without it the scene panel and the Pester pictures are not shown and the phone apps use VISF's own tiles. |

### What was tested

<!-- For each release: put the versions of the last test in this table, and check the two paragraphs under it. -->
<!-- When releasing: check that the DLL in `release` is the one that was played. -->

One person played it on one Windows PC, with other mods loaded.

| | Version |
|---|---|
| VISF-VISE-Port | 1.1.0 |
| VODKA | 0.9.1 |
| VISE | 0.9.8 |
| Custom Radio | 2.0.1 |

The following test history applies to the original release, before the fluid update.

Test builds of 1.1.0 were played: the questions, Strangers in Contacts, contacts who write, the phone messages, Lucia's clients, somebody hired who leaves unpaid when a mission begins, "Dismiss All Followers" outside a mission (it charges once), clothes in the twerk and in one scene with a partner with Protagonist Swap, and the settings after a restart. In the last builds, also: the options of Lucia and Jason without hanging out first, on foot and alone with them in a parked car, the new Fappages page, the Scenes settings, Fluid Effect with 3D Fluid off, and the phone messages, with no crash in those sessions. In an earlier build, a three-person scene. The automatic tests pass.

**What was not tested.** LARP, Linux, other versions of the game, VODKA, VISE or Custom Radio, and playing without VISE. Other mods may conflict. New in 1.1.0 and not seen in the game yet: "Dismiss All Followers" during a mission, before the person leaves on their own, and that no contact writes during a chase. Also not tested or not confirmed: installing from zero, updating from 1.0.0, Mandy's options in her house, and 3D Fluid: the game accepts its particles, but they were not seen in the last test.

## Mods Compatible (Tested)

Played together with VISF by one person on one PC, with no problems seen. These mods are not part of VISF. A mod that is not here was not checked.

<!-- Only mods and versions that were really played with VISF. One row for each. -->

| Mod | Version | Recommended setting |
|---|---|---|
| Protagonist Swap | 3.0 | Press F5 and set **Lucia's wardrobe** to **ON**. With it off, that mod puts its own outfit on Lucia when VISF takes clothes off or gives them back; `intimacy.clothes_guard`, on by default, is there to stop that: it worked in the twerk and in one scene with a partner. |
| VICEHUSTLING | 1.7.1 (with small local changes) | None |
| Homestead | 0.3.0 | None |
| Kerosene | 0.14.5-alpha | None |
| Custom Radio | 2.0.1 | None |
| DriveHUD | 2.1.1 | None |
| Mirror Styles | 1.0.2 | None |
| TAMED | 0.7.44 | None |
| LarpBot | 1.7.1-beta (without its F7 key) | None |
| SilkPath | 0.6.3 | None |
| HelpMe | 1.1.0 | None |
| Open All Interiors | v1 | None |

## Installation

Close the game first. `VODKA` below is the folder with `vodka.exe`.

1. **Remove the original VISF DLL** (`bbc_mods.dll`), if you have it. Only one VISF can run. Do not delete `xinput1_4.dll` if you use VISE: VISE has a file with that name.
2. Copy `release\visf.dll` to `VODKA\mods\visf.dll`.
3. Copy `release\intimacy` into `VODKA\mods`, so that you have `VODKA\mods\intimacy\packs`, `VODKA\mods\intimacy\pester` and `VODKA\mods\intimacy\apps`. The animations are in `packs`; without them no scene can start. **If you put your own pictures there, read [Updating from 1.0.0](#updating-from-100) first:** files with the same name are replaced.
4. Copy `release\mods.ini` next to `vodka.exe`. VODKA does not come with this file; it is made for this mod, and without it VISF stays off. **If you already have a `mods.ini`, do not replace it:** add these lines to it. If it already has some of them, change those, because only the first line of each key counts.

   This file turns on the options you see in the screenshots. To turn one off, put `0`, or change it in the game. The values without the file are in [Settings](#settings-modsini).

5. Start the game and open the pause menu. If you see **VISF Settings**, the mod is installed. If not, look at the log: `VODKA\logs\visf.log`.

### Updating from 1.0.0

Close the game, then:

1. Copy `release\visf.dll` over the old one.
2. Copy `release\intimacy` into `VODKA\mods` too. With only the DLL, the ten new packs are missing, and three-person scenes cannot start.

**Your own pictures.** Copying the folder replaces files with the same name in `intimacy\pester` and `intimacy\apps`. If you changed any of them, do one of these:

- Copy only `release\intimacy\packs`. The pictures are the same as in 1.0.0, so nothing is missing.
- Or make a copy of your `pester` and `apps` folders first, and put it back afterwards.

If you changed a file inside `packs`, make a copy of that one too.

Your `mods.ini`, your keys and your saved contacts still work, and the new options that are on by default need no line.

### Uninstalling

Delete `VODKA\mods\visf.dll`, and delete `VODKA\mods.ini` or, if other mods use it, only its `intimacy.` lines.

VISF's `Pester-UI-Patcher.exe` is not needed for the pictures if you use VISE and turn on `intimacy.pester_photos`.

## How to use it

1. Play as Jason, outside missions and with nobody following you. Walk up to an adult woman on the street or in a club, with empty hands (no weapon).
2. Hold aim on her from close by (right mouse button, or LT / L2). The options appear at the bottom right.
3. Keep aiming and choose:
   - **Smooth Flirt**: E, or D-pad right.
   - **Bold Invite Home**: C, or right stick click (R3).
4. She may say yes at once. If not, a short chat opens: pick the replies she likes to convince her. If she says no in the end, wait three minutes or try someone else.
5. If she says yes, she follows you. Aim at her again to see the new options.

With three-person scenes turned on, you can also do this while one person follows you.

You can change the keys in **Pause > VISF Settings > Keybinds**. All the controls are in [Controls](#controls).

### Three-person scenes (experimental)

Off by default. Turn on **Pause > VISF Settings > Scenes > Three-Person Scenes (Experimental)**, or write `intimacy.enable_trio = 1` in `mods.ini`. You also need the new packs in `VODKA\mods\intimacy\packs`.

- With it on, up to two people can be with you at once. With it off, only one.
- There are scenes for Jason with two women, and for Lucia with two men. Other groups have none in this version.
- Have both people close to you, on foot, on clear ground or beside a bed. Then use Quick Start, or aim at one of them.
- There are none in a car, against a wall, or on other furniture.
- **With Lucia or Jason as the third person:** ask them to hang out first, in the game, and have somebody else following you. If you have not asked, their options still appear when you aim at them from close by, on foot, for the two of you.

### Twerk

Playing as a woman, on foot, with empty hands and outside missions, hold aim anywhere, even with nobody there. **Twerk** appears at the bottom right: E, or D-pad right. T and LB + D-pad down still work without aiming. It needs `intimacy.escort_dance`, which is on by default.

- It works for Lucia, and for any look put on Lucia with a character swap mod. It does not work for a woman put on Jason, or for one built from the character's own model (`characters_own_body = on` in Protagonist Swap). T has the same limits.
- It is not there when you aim at the person who is with you, while somebody follows you (unless he is a paying client), when another option uses the key, or while you already dance, work in the club, have a question open, use the phone or are in a vehicle.
- Next to a pole, **Dance on Pole** is there too, on its own key: F, or Y.

## Settings (`mods.ini`)

`1` is on, `0` is off. These are the values when there is no `mods.ini` or it does not have the key. The `mods.ini` in `release` turns on `intimacy.enabled` and the options of the first table that are off without it, except `intimacy.enable_trio` and the two that only write in the log.

Added by this fork:

| Key | Default | What it does |
|---|---|---|
| `intimacy.pause_menu` | 0 | Keeps the VISF Settings page when other mods use the pause menu too. Read when the game starts. |
| `intimacy.focus_prompts` | 0 | Options appear when you hold aim on someone with empty hands. |
| `intimacy.focus_direct` | 0 | Needs `focus_prompts`. The choices are the options themselves, on foot and in a parked car. Needed for the focus options with a controller. |
| `intimacy.flirt_hold` | 0 | The person stands still during the flirt talk. |
| `intimacy.street_follow` | 0 | People met on the street follow with direct orders. |
| `intimacy.scene_prompts` | 0 | Three on-screen controls during a scene. |
| `intimacy.scene_panel` | 0 | A panel with every control of the scene. Needs VISE. |
| `intimacy.scene_panel.controls` | `auto` | "Panel Shows": `auto`, `keyboard` or `controller`. |
| `intimacy.talk_text_size` | `normal` | "Text Size": the sentences at the bottom of the screen in a talk: `small`, `normal`, `large` or `very_large`. |
| `intimacy.modal_names` | 0 | The partner question shows the person's name. |
| `intimacy.pester_photos` | 0 | Pester pictures and app icons through VISE. |
| `intimacy.pester_men_photos` | 1 | For Lucia: sharper photos of the men in Pester, and the same faces for the clients in Fappages with the same names. They are read from your own copy of the game. Needs VISE and `pester_photos`. |
| `intimacy.phone_notices` | 1 | "Messages As Phone Notices": Lucia's clients and Jason's dates write to the phone, with their picture, and what you send from a chat is a light blue balloon. With 0 it is a small line on the screen, as for payments. Needs VISE. |
| `intimacy.contact_texts` | 1 | "Contacts Write To You": every one or two days of the game, one of your contacts writes first. See "Contacts who write to you" below. |
| `intimacy.mission_dismiss` | 1 | Not in the menu: whoever you invited or met leaves when a mission begins, and you pay nothing. The game's own Lucia and Jason stay. A street client or a shift at the club is not cut short when a mission begins. During a mission "Dismiss All Followers" is free too (not seen in the game yet). Read when the game starts. |
| `intimacy.fappages_page` | 1 | Not in the menu: the new page of Fappages. Needs VISE. 0 brings back the old one. Read when the game starts. |
| `intimacy.enable_trio` | 0 | "Three-Person Scenes (Experimental)": up to two companions, and scenes for three. See "Three-person scenes" above. |
| `intimacy.climax_fluid_probe` | 1 | "Fluid Effect": a visual effect during scenes, on its own key. Needs VISE. |
| `intimacy.scene_refill` | 0 | Fills health and the special ability after a scene of 10 seconds or more. |
| `intimacy.clothes_guard` | 1 | "Clothes Safe From Other Mods": mods that dress people do not change what is taken off in a scene, nor what comes back after it, nor what you take off in a dance. Tested in the game with Protagonist Swap, in the twerk and in one scene with a partner. 0 turns it off. |
| `intimacy.contacts_log` | 0 | For development, and not in the menu: writes in the log how the game's Contacts app is made (`VISF-CONTACTS`). It changes nothing. Read when the game starts. |
| `intimacy.mandy_log` | 0 | The same for what the game does with Mandy near her house (`VISF-MANDY`). |

From the original:

| Key | Default | | Key | Default |
|---|---|---|---|---|
| `intimacy.enabled` | 0 | | `intimacy.auto_undress` | 1 |
| `intimacy.strangers` | 1 | | `intimacy.erect_pose` | 1 |
| `intimacy.free_scene_movement` | 0 | | `intimacy.breast_physics` | 1 |
| `intimacy.flirt` | 1 | | `intimacy.butt_physics` | 1 |
| `intimacy.escort_dance` | 1 | | `intimacy.auto_size_align` | 1 |
| `intimacy.escort_solicit` | 1 | | `intimacy.scene_camera` | 1 |
| `intimacy.strip_club_job` | 1 | | `intimacy.scene_toasts` | 1 |
| `intimacy.partner_prompts` | 1 | | `intimacy.ds_triggers` | 1 |
| `intimacy.safehouse_interactions` | 1 | | | |

Settings with more than two values. Use one of the words, or its place in the list, from 0. Anything else is the default.

| Key | Default | In the menu | Values |
|---|---|---|---|
| `intimacy.flirt_difficulty` | `normal` | Dates, "Rejection Chance" | `normal`, `easy`, `hard`, `always_yes` |
| `intimacy.lucia_fappages_mode` | `clients` | Jobs, "Fappages" | `clients` (she takes paying clients), `hire` (she hires escorts) |
| `intimacy.rumble_level` | `low` | General, "Vibration" | `off`, `low`, `medium`, `high` |
| `intimacy.ds_haptics` | `medium` | General, "DualSense HD Haptics" | `off`, `subtle`, `medium`, `strong` |
| `intimacy.scene_panel.controls` | `auto` | Scenes, "Panel Shows" | `auto`, `keyboard`, `controller` |
| `intimacy.talk_text_size` | `normal` | Dates, "Text Size" | `small`, `normal`, `large`, `very_large` |
| `intimacy.device_view` | `keyboard` | Keybinds, "Show" | `keyboard`, `controller` |

The animation pack is chosen again each time. The keys are in `intimacy-keys.ini`.

**Strangers is on by default.** When a woman says yes to Jason, she is saved as a contact with a portrait. The portrait is a picture of the game window only, and it is not taken if she, or anyone else in the picture, is not dressed. If it is so dark that her face cannot be seen, it is made lighter. Contacts and portraits stay on your PC, in the `strangers` folder next to `vodka.exe`.

To turn it off, use the **Strangers (Jason's Contacts)** switch in **Pause > VISF Settings > Phone**, or write `intimacy.strangers = 0` in `mods.ini`. Nobody new is saved then, and the saved ones are not in Contacts, but they stay on your PC until you delete them.

**Where they are.** Playing as Jason, open **Contacts** on the phone. In the first list, below Mandy, are **Strangers** and the last three women you met. Choose one to open her chat. **Strangers** opens the list of everybody, up to 31; go back to leave it. There is no Strangers app any more, and Pester can be off. Nothing of this is written in your saved game.

While a message of the mod is on the screen, the button that takes the phone out opens the chat of the person who wrote it, if there is one.

To delete saved contacts:

- **One:** go to her row in Contacts, without opening the chat, and press **Remove** twice: Y (controller) or F (keyboard). The row in the button list shows the key. Delete works too. If you gave Y another key in VODKA, it is that one; if the row is not there with the keyboard, use Delete.
- **All:** in **Pause > VISF Settings > Phone**, go to **Delete All Strangers Contacts**, under "Clean Up". Step right, wait a second, then step right again within 8 seconds. Works with Strangers off too.

This cannot be undone. The photo slots of deleted contacts can be used again after you restart the game.

### Contacts who write to you

Every one or two days of the game, one of your contacts writes first. The message is a notice on the phone, and the question is in their chat with three answers: **On my way.**, **Maybe later.** and **Not tonight.** Only the first one is an invitation, the same as if you had written. The other two end it.

- Jason hears from Strangers, Mandy and people of Pester. Lucia hears from her own five contacts and people of Pester. Nobody of Fappages writes.
- Only one waits at a time, and after 12 hours of the game nobody waits any more.
- Never on a mission, in a scene, a chase or a talk, at work, or with company.
- During a mission nobody can be invited from the phone. You can answer after it.
- The dates are in `strangers\texts.txt`. Nothing is written in the saved game.

To turn it off: **Pause > VISF Settings > Phone > Contacts Write To You**, or `intimacy.contact_texts = 0` in `mods.ini`.

## Controls

Defaults. All can be changed in VISF Settings > Keybinds or in `intimacy-keys.ini`. With the `vodka_safe` preset (`preset = vodka_safe`), F10 is not used, because VODKA uses it.

| During a scene | Keyboard | Controller |
|---|---|---|
| End the scene | Backspace or F10 | LB + B |
| Next / previous stage | `]` / `[` or PgUp / PgDn | LB + D-pad right / left |
| Next / previous animation pack | `\` or Insert / Delete | LB + X / LB + A |
| Faster / slower | `+` / `-` | LB + D-pad up / down |
| Change camera | F6 | LB + RB |
| Turn the camera | Mouse, or I J K L | Right stick |
| Zoom | Wheel, or O / P | LT / RT |
| Change undress level | F9 | LB + Y |
| Move the scene | Numpad 4 6 8 2 7 9, `/`, `*` | Hold RB + sticks or D-pad |
| Who is moved / reset position | Numpad 0 / Numpad 5 | reset: RB + left stick click |
| Male angle | Numpad 1 / 3 | not set |
| Fold the panel (fork) | Numpad `.` | none |
| Fluid Effect, if it is on (fork) | Hold U | none |

| Outside a scene | Keyboard | Controller |
|---|---|---|
| Mandy, after her mission Pipework | as Jason, look at her: "Have Sex (Nude)" or "Have Sex (Her Bikini)". Also with one person with you, not with two | the same |
| Quick start with someone near | F8 (F12 is in the list too) | LB + D-pad up |
| Twerk, playing as a woman | T, or hold aim and E (fork) | LB + D-pad down, or hold aim and D-pad right (fork) |

| When the mod asks something (fork) | Keyboard | Controller |
|---|---|---|
| First answer | C | X |
| Second answer | E | A |
| Leave without choosing | R or Backspace | B |

| With `focus_prompts` and `focus_direct` (fork) | Keyboard | Controller |
|---|---|---|
| First option on the focused person | E | D-pad right |
| Second option | C | Right stick click |
| Send Home, hold one second | Shift | A |
| In a parked car: front seat, hold 3 seconds | X | X |
| In a parked car: back seat, hold 3 seconds | R | B |

After the seat, each option shows its own button. The buttons use Xbox names.

The answers float next to the person you talk to, or are at the bottom right when they do not fit there. In the flirt chat the hearts over her head are her interest: four and she comes along, none and it is a no. If she says yes at once, the four fill up one by one. The size of the sentences at the bottom is **Text Size** in Pause > VISF Settings > Dates.

## Known limits

- The original's own limits remain: it is a work in progress, and bodies can clip.
- One companion follows at a time. With three-person scenes turned on, two.
- Three-person scenes are experimental, and only for Jason with two women or Lucia with two men.
- Fluid Effect is experimental. This build has not been tested in-game.
- With two companions there are no options for the seats of a car.
- With keyboard and mouse, the mouse does not turn the camera while the scene uses Game Camera. Change camera with F6.
- The panel shows PlayStation and Xbox names together, because the mod does not know which controller you have.
- If a row of the panel or a menu cannot be drawn, the mod falls back to the simpler prompts and writes the reason in the log.
- One Pester profile of the original is deliberately empty and is never shown, so there are 49 women, not 50.

## The animations and pictures

`release\intimacy\packs` has 25 packs with 196 positions:

| Packs | Positions | When they are used |
|---|---|---|
| 15 of VISF `v0.1.25-wip` | 142 | Always. |
| `foot_balance`, `foot_edge`, `foot_furniture`, `foot_pleasure`, `foot_worship` | 22 | Always. |
| `threesome_mff`, `threesome_mmf` | 26 | With three-person scenes turned on. |
| `foot_tandem`, `pair_ff`, `threesome_fff` | 6 | Not yet: they are included, but this version has no way to choose them. |

The 15 packs of VISF are as they were, except for small settings of three positions in `public_wall`. The names found in the source clips are in [CREDITS.md](CREDITS.md). According to the maintainer of this fork, all the animation packs are free to use. There is no written license in the files. The animations of VISF, and the new ones that carry an author's name, are used with the permission of fxceless and of those authors, who told the maintainer of this fork that they are free to use. For 20 of the new positions the source is not recorded. Anything will be corrected or removed at its author's request.

`release\intimacy` also has 49 Pester portraits and 2 app icons, one portrait for each profile. The mod works without them: Pester then shows the game's own pictures. They come from [QQxiaoming/VISF-port-vise](https://github.com/QQxiaoming/VISF-port-vise); see [CREDITS.md](CREDITS.md).

## Building

You need Windows, Rust 1.88 or later (made with 1.100.1, `x86_64-pc-windows-msvc`) and the Visual Studio 2022 C++ build tools. In PowerShell, from this folder:

```powershell
$env:CARGO_TARGET_DIR = "$env:TEMP\visf-target"
# Optional: keeps your own folders out of the DLL.
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$PWD=visf", "--remap-path-prefix=$env:USERPROFILE\.cargo=cargo", "--remap-path-prefix=$env:USERPROFILE\.rustup=rustup" -join [char]0x1f
cd payload
cargo test --release --lib --locked -- --test-threads=1
cargo build --release --locked
```

The result is `bbc_mods.dll` in `visf-target\release`; rename it to `visf.dll`. The other tests run with `cargo test --release --lib` in the main folder and in `mods\intimacy`. In `payload`, keep `--test-threads=1`: those tests patch code in memory and, run at the same time, the test program sometimes crashes. Without `--lib` the documentation tests fail, as in the original.

`loader` is the original's `xinput1_4.dll` loader. It is not needed with VODKA and is not in `release`.
