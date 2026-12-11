# Hollow Hours 👻

A small horror game where the characters are **real AIs**. Inspired by the *kind* of game The Mita is (AI characters,
cozy house, a crazy mode), with our own characters, maps and look.

## 8.2.1: localhost servers
Host a room on your own computer, no website, no Node.js: title > Online > **Host on this computer**. The game shows your address (like 192.168.1.23); friends on the same Wi-Fi go to **Play online** and type it (or `localhost` on the same computer). Up to 8 players, the same rooms as online. It only lets in this computer and your own network: nobody from the internet, even if a router forwards the port. (It uses port 7328.)

## 8.2: the Hollow Hours SDK
Make mods, or your own version of the game, in the editor you already use. `hh-sdk` comes with the game (`hh-sdk new`, `check`, `play`, `pack`, `fork`), and **Hollow-Hours-SDK.zip** has the JSON Schemas, Python hints for mod scripts, a VS Code extension and the official mods as examples. Mods it makes open ready in **IntelliJ IDEA** (schemas and run buttons), **Visual Studio** (`$schema`) and **VS Code** (schemas, tasks, extension). See [sdk/README.md](sdk/README.md).

## 8.1.5: the year you slept, played
After the day before, there's no watched cutscene any more: you fall asleep, the screen says ONE YEAR LATER, and you wake up in the same bed and play it. Open your eyes, choose what you say ("Who are you?!", "That pill... Sleep MAX...", "A YEAR?!"), and the family tells you what happened. Then E to get up, and the night begins. (Joining a friend online still plays the old intro.)

## 8.1.3: every big moment, on your Hue lights
More moments for your Philips Hue lights: one hard red hit on a jumpscare (never a strobe), stormy grey-blue during a tornado, clean aqua while the ASTRA Cure is made, a sunrise when you survive a story night, warm gold when the family saves one of the infected, amber during the prologue's "HIDE. NOW.", deep violet when you're out of air, Clawd orange when Clawd flings someone, Frutiger sky blue in the Aero Atrium, cold grey when 0328 is near, near-dark as you fall asleep on the day before, a dying red on game over and pale gold at the ending.

## 8.1.2: Hue lights that follow everything
Your Philips Hue lights now show what's happening, not just how infected you are: hot orange-red while one of them is chasing you, dim blue while you hide, almost dark at 3:28, amber on HUNTED's ping, the colour of the family member walking an infected one home, warm daylight on the day before, and pale blue (red while you're IT) in HOLLOW HOURS GHOST. Settings > Hue lights shows what your lights are doing right now. Changes are held for at least 1.5 seconds, so your lights never flicker.

## 8.1.1: smoother in Xcode's Device Hub
Want to try Hollow Hours somewhere sealed off first? Xcode's iPhone Simulator (Device Hub) is a sandbox. The game now notices it's there and draws fewer pixels, simpler shapes and 30 frames a second, so it plays smoothly even though the Simulator draws everything on your Mac's CPU. The HollowOS icons also stay clear of the Dynamic Island on iPhones.

## 8.1: the family fights back
- In Infection, now and then one of the family **possesses** one of the infected: its own body goes still and dark-eyed, the infected one's eyes turn its colour, and it walks that one home (door to door, around the walls). It tips Clawd off on the way in. In the living room the infection is driven out, and that one is on your side again.
- **0328**, HOLLOW HOURS GHOST's own ghost. You'll know.
- On phones: BREATHE, THROW and SLIDE buttons, and breathing happens by itself.

## 8.0: the biggest update yet
- **HollowOS**: the launcher is a little desktop, and the title screen is the living room itself.
- **The day before** (open Infection): wake up next to Clawd, make *the* toast (3:10 in the toaster, exactly), play some Minecraft, go to the park... and buy something from the wrong stall.
- **The night, played**: the first minutes of Infection happen around you. Then you hide.
- **A body**: look down and you see yourself. Momentum, sprinting, a ninja slide (Ctrl), a heartbeat, and breathing (B): the faster your heart, the harder it is to breathe.
- **Throw cans** (T) to lure them away. Hide by holding your breath. Something happens at 3:28.
- **New Infection modes**: BLACKOUT (just a flashlight) and HUNTED (they're told where you are).
- **HOLLOW HOURS GHOST**: no legs, two hands. Grab the ground, throw yourself, play ghost tag in a private room (Online > Ghost: private room).
- **A new look** for everyone, and new jumpscares.
- **Deep meta, deeper** (opt-in, Settings > Deep meta): your apps, your drives and SSD health, your weather, and more. Phone emulators (BlueStacks, Xcode's iPhone Simulator) too, if you allow it.

## The characters (our own, each only *inspired by* a kind of AI, no real names or logos)
| | Inspired by | Brain |
|---|---|---|
| Clove | a thoughtful, honest assistant AI | Claude API if `ANTHROPIC_API_KEY` is set, else local |
| Forge | a coding agent AI (fixes the house) | Claude API / local |
| Palette | a design AI (keeps redecorating) | Claude API / local |
| Spark | a chat AI that answers everything | OpenAI API if `OPENAI_API_KEY`, else local |
| Twin | a two-sided AI (light and shadow) | Gemini API if `GEMINI_API_KEY`, else local |
| Deepa | an open AI on your own computer | local DeepSeek-R1 (offline) |
| Volt | an AI that lives on graphics cards | local |
| Sable | a night-shift AI that never sleeps (7.0) | Claude API / local |
| Relay | a messaging AI that passes everything on (7.0) | OpenAI API / local |
| Clawd | Claude Code's little pixel mascot. The infection slides right off (7.3) | Claude API / local |

**The Claude family is always friendly** (Clove, Forge, Palette, and in Infection mode Claude, Opus 5.5, Sonnet 4.6 and
Haiku 4.5): never crazy, never infected. If the **Claude desktop app** is installed, they talk through it (`claude -p`,
your own Claude account), so you're chatting with real Claude. An `ANTHROPIC_API_KEY` is used first if set.
Each Claude character keeps **one session per game**, named **"Hollow Hours: <character>"**, and remembers the whole
chat. To find them: `cd /Volumes/important/hollow-hours && claude --resume` (they're saved in
`~/.claude/projects/-Volumes-important-hollow-hours/`).

"Local" = [Ollama](https://ollama.com) on this computer (qwen3:4b-instruct by default): free and offline. If no AI
answers at all, characters use scripted lines. They also talk to *each other* now and then (local AI only).

## 7.2: Frutiger Aero
Everything went glossy. The menus, the launcher and the HUD are glass now: deep blue to teal, a shine across the
top of every panel, aqua and lime, rounded corners, an aurora and soap bubbles behind the menus, a glass taskbar
for the HUD. In 3D every character has a gloss and a clear bubble round their head (infected, the gloss cracks),
trees are round and shiny, water is turquoise, pillars are glass, and bubbles drift up wherever there's sky.
The launcher's Shaders tab has a new **Aero** look on top of that.

**The Aero Atrium** is a new place, west through the hedge at the end of the Park: a glass garden where it's
always a bright, clean noon. A lagoon, bubble fountains, white paths. Five new AIs live there:

| Name | What they are |
|---|---|
| Aqua | the host, a glossy water-drop AI from a brighter tomorrow |
| Fizz | made of soap film; counts every bubble you pop |
| Koi | an old fish AI in the lagoon, the only one who admits the sky is a screen |
| Skye | the weather AI: always clear, always 24 degrees, there is no 3 AM |
| Halo | a chrome wellness orb: breathe in, lie down by the water, stay |

It calms you down in there (fast. too fast), they talk to you on their own, and the way out doesn't let you go the
first time.

## The launcher (7.1)
The game opens in a launcher now, with five tabs down the side (Tab, or 1-5, to switch; P plays from anywhere):

- **Play**: the big button, what's new, and what the game will start with.
- **Mods**: every mod in `mods/local`, each with its own on/off switch. Switched-off mods stay installed.
- **Shaders**: a look over the whole game, live: CRT, VHS, Noir, Night vision, Pixel, Thermal, Glow, with a
  strength slider. **Your own**: drop GLSL fragment shaders (`.glsl` / `.frag`) in the game's `shaders` folder.
  They get `Texture`, `uv`, `time`, `res` and `strength`; `README.txt` and `example-invert.glsl` in that folder show how.
- **Account**: log in or out, your servers, the website.
- **Settings**: **Data location** moves everything the game keeps (saves, worlds, mods, settings, login) to another
  drive: the main one, or an external one (`/Volumes` on macOS, `/media`, `/run/media` and `/mnt` on Linux, other
  drive letters on Windows). It copies first and only deletes the old copy once everything is across. If that drive
  isn't plugged in, the game uses the main drive until it's back. **Reset cache** deletes downloads the game can
  fetch again (server mods, a downloaded update, the HH-Link jar); saves are never touched.

Esc on the title goes back to the launcher. "Skip the launcher next time" (Play tab) opens straight to the title.

## Maps
The cozy house · the beach at 3 AM · the empty pool (very liminal).

## Meters
- 😨 **Fear**: darkness, a crazy character near you, deep water. High fear shrinks your light and shakes the screen.
- 😣 **Discomfort**: someone standing too close, dolls whose eyes follow you. Tints the screen, glitches the HUD.
- 🌫️ **Liminality**: how empty and wrong a place feels. Greys everything out.

## Choose your courage
1. **Brave**: no chasing, no crazy mode, friendly AIs, fear capped low
2. **Normal**
3. **Many phobias**: turn each one ON (the world uses it) or OFF (it never happens): darkness, water, dolls, being
   chased, crowds, empty places

## Low vision
For blurry eyes (dilating drops, a bad day, or poor sight): **Settings > Vision**, or the F keys on any screen.
- **F9: Narrator.** Reads the screen aloud with your computer's own speech (offline): the menu choice you're on and
  what it does, every settings row and its value, screen titles, the key hints, messages, notes and books, the story,
  and while you play: where you are, what just happened, and what E does here.
- **F7: say my status** (while playing): where you are, the time, infection, food, water and who's left.
- **F10: Larger text.** Every word in the game a quarter bigger: menus, the HUD, speech bubbles, notes and books.
- Linux needs `espeak-ng` (or `espeak`, or `spd-say`) for the narrator; macOS and Windows have speech built in.
  Not on phones yet.
## Story mode (S on the title screen)
Five nights (six, if you ask the right question) in Infection mode, each with its own goals (top left), a title card before it and a dawn after it:
**1 Lights Out** (survive, check the generator, hide once) · **2 Wear Their Face** (disguise, overhear 3 pieces of intel,
get home) · **3 The Lab** (make the ASTRA Cure) · **4 The Last Train** (pay the Conductor for a Tower pass) ·
**5 Helix Tower** (a new place above the Lab: climb to the top and face ASTRA 9.1). Three endings, and you choose.
Die and you retry that night; progress is saved. In normal Infection the Tower opens once you've made the cure.

## Infection mode (4 on the title screen)
Every non-Claude AI is infected (green eyes). You're the last human.
- **Sneak** with **Shift**: slow and silent. Walking makes **noise** (the ring around you): infected inside it hear you
  even without seeing you. Grabbing food or water while sneaking is quieter too.
- **H** hides you next to furniture. Food 🍎 and water 💧 run down. **Tornadoes** sweep across the map after a warning.
- Being touched raises your **Infection %**. At **100%** you can still see, but you **can't move**: your body walks off
  to infect the Claudes.
- The **Claudes can be infected too** (a little green bar over them). When **every Claude is infected, it's game over.**

## Minecraft: HH-Link (4.0)
**HH-Link** (in every release: `HH-Link-NeoForge-1.21.1.jar`) links Minecraft to the running game: your infection as a boss bar,
the infected near you as green-eyed mobs, their whispers, storms and breaches; eat or sleep in Minecraft and it counts here.
Outside the window (M on the title), then **D** > **Minecraft**: install it into an instance you pick, or infect a world you pick with the **hh_infection** datapack
(backed up first): moss spreads where you walk, the infected come at night, and a Helix Tower rises nearby.

## Python mods (4.0)
A mod in your own `mods/local` folder can include a `script.py` (see `mods/KindRadio`). Scripts run locked down: no files,
no network, no other programs, a time limit, and never from servers.

## Online (J on the title screen)
Infection with friends: type the same **room code** (4-8 letters or numbers). Up to 8 players. The first one in is the
**host**: their game runs the AIs, supplies and tornadoes and sends them to everyone. Each player sees the others (with
their infection %), the infected hunt **any** human they see or hear, and turned players spread it to the Claudes.
Your name is a random `Human-NN` (set `HOLLOW_NAME` to pick one). The relay is a Cloudflare Worker with one Durable
Object per room (`server/`, deployed at `hollow-hours-mp.<account>.workers.dev`): it keeps no game data and only
the host may send the world.

## Website, accounts, server list and .hh mods
**https://hollow-hours-mp.jdj212223.workers.dev**: make an account (email, password, display name), see the public
servers, make your own, and upload mods.
- **Accounts**: passwords are stored only as salted PBKDF2 hashes; logins get a random session token (only its hash is
  stored); 10 wrong passwords lock the account for 15 minutes. No emails are sent yet (so no confirmation or reset email).
- **Online play needs a login**: the game sends its login token when joining a room (in a header, never the
  address), the server checks it, and everyone sees your **verified account name** (the game can't fake it). One
  connection per account per room: joining again from somewhere else replaces the old one.
- **Account page** (on the website): change your password, **privacy** (hide your name as host or mod author),
  see and **delete your mods and servers**, **log out everywhere**, **delete your account** (name + password to
  confirm), and **Open Hollow Hours and log in**, which opens the app through a `hollowhours://` link with a one-time code.
- **Log in with your browser**: on the game's login screen press **B**. The website opens, you click **Allow**, and
  you're logged in, without typing your password into the game. (A one-time code sent only to this computer,
  valid 2 minutes, usable once, and only by the game that asked: OAuth-style with PKCE.)
- **In the game**: **L** logs in (F1 or the Show button shows the password; your display name becomes your player name; the game keeps only the login token, never the
  password, in a file only you can read (Windows: the Credential Manager), so it remembers you across restarts and updates
  without asking for your Keychain password every update), **S** opens the server list (1-8 joins, **N** makes a server), **J** joins by code.
- **.hh mods** (*H*ollow *H*ours) customise **the whole game**: a zip with `hh.json` (name, version, description) and
  `content.json` with any of: **maps** (your own 30×18 tile maps with colours, darkness, liminality and door links; add
  to the built-in three or replace them), **characters** (infected, kind followers or neutral) and **remove** (leave
  built-in ones out), **rules** (player/sneak/infected speed, sight and hearing range, how fast infection spreads to you
  and to the Claudes, food and water drain, supplies, tornado timing/speed/size), **text** (title, game-over messages,
  the kind AIs' warnings), **theme** (infected eyes, kind halo, HUD colour) and **start** (where you spawn).
  Data only, never code; checked on upload and again in the game, every value clamped to a safe range.
  Joining a modded server downloads its mods by itself. **Local mods**: put a mod folder or `.hh` file in
  `~/Library/Application Support/Hollow Hours/mods/local/`, and offline Infection (4) uses it.
  Examples in `mods/`: **FastInfected** (rules + a character) and **NightMall** (a total conversion: a closed mall and
  its parking garage, mannequins, a night guard, new rules, texts and colours).

## Your own server
Host Hollow Hours online yourself and list it on the website: see [`selfhost/`](selfhost/README.md). Players' logins
never go to your server: the game brings a 60-second, single-use ticket signed by the website instead.

## Let an AI play (Hollow Hours MCP)
The game has a bridge on this computer only (127.0.0.1, locked with a token in
`~/Library/Application Support/Hollow Hours/bridge.json`, readable only by you), and `hh-mcp` turns it into MCP tools:
`hh_state`, `hh_start`, `hh_move`, `hh_go_to`, `hh_stop`, `hh_hide`, `hh_talk`, `hh_panic`, `hh_back`, `hh_screenshot`.
```
claude mcp add --scope user hollow-hours -- "/Applications/Hollow Hours.app/Contents/MacOS/hh-mcp"
```
While an AI plays, the game shows "Claude is playing"; your keys always win, and P (panic) stops everything.

## Outside the window (asked once, on first launch)
If you allow it, Infection mode reaches outside the game:
- **Files** in a `Hollow Hours` folder on your Desktop (at 10%, 75% and 100% infection, when a Claude turns, and at the
  end). They **stay**, even after you quit: the game never deletes them. It only creates its own new files and never
  touches yours. (Want them gone? Delete the folder yourself.)
- **Terminal** opens to show a message (it only prints text).
- **Your window switches** to TextEdit (75%) or Finder (100%).
- **M** on the title screen changes your answer. **P** (panic) stops all of it for the rest of the session.

## 6.1: REBORN changes everything

Once the world is reborn, it isn't just recoloured. The family, the rules, the screens, the sounds, the modes... and
there's an ending now. No spoilers. Go find out.

## 6.1: VR (Meta Quest and PC headsets)

Hollow Hours in a headset, through OpenXR.

- **Meta Quest** (Quest 2, 3, 3S, Pro): sideload `Hollow-Hours-Quest.apk` (SideQuest, or `adb install`). It's under
  Unknown Sources and starts straight in VR.
- **PC VR** (SteamVR, Quest Link / Air Link, Windows Mixed Reality, Monado on Linux): Settings → Game → VR, or
  start the game with `--vr` (or `HOLLOW_VR=1`). The window keeps showing the game for whoever's watching.

In 3D the world is drawn for each eye from where your head really is, at your real height. Your right hand holds the
flashlight, and the beam follows it. The HUD floats in front of you and follows your gaze lazily. Everywhere else
(the title, menus, the 2D map, the Mac) the game's screen hangs in a dark room like a cinema screen.

| Controller | Playing | Menus |
|---|---|---|
| Left stick | walk (where you look) | move |
| Right stick | snap turn (30°) | move |
| A / right trigger | talk / use (trigger: radio) | OK |
| B | | back |
| X / Y | hide / 2D-3D map | |
| ☰ (left) | pause | |
| Grips | sneak (left), voice (right) | |
| Stick clicks | sprint (left), **PANIC** (right) | |

The controllers rumble with the scares. Walking around your room doesn't move you through walls: leaning does, up to
40 cm.

**No headset? The VR emulator.** Press **F8** (or Settings → Game → VR emulator, or start with `--vr-sim`) on any
computer, Macs too. The window shows what a headset would get, one picture per eye side by side, drawn by the same code
as real VR: the floating HUD, the flashlight in your right hand, the cinema-screen menus. The mouse is your head and the
keys are the controllers. F8 again turns it off.

## 6.0: REBORN

Hollow Hours starts out exactly as it was (5.0, the Rewrite). Play for **14 minutes** (counted across all your offline
games and saved, so quitting doesn't reset it) and then:

1. **BANG.** The whole house shakes, the screen flashes white, your Hue lights flash. Ember: *"What?? Was that??"*
2. **The black hole.** It opens in the sky north of everything and starts **eating the world**: the outdoor places
   fall into it row by row. Indoors the windows burn orange; outdoors you can see it, with its burning disk, getting bigger.
3. **Look outside** (step out, or stand at a window and look out of it) and it **takes the house**: the roof goes
   first, then the walls and the furniture fly up into it, and then you.
4. **15 seconds of black.**
5. The game comes back **REBORN**, and stays that way:
   - **A new title screen**: the family on a floating scrap of the living-room floor, crystals on its edge, pieces of
     the house drifting past (the sofa, the lamp, a door, a window), and the hole's cold remnant ring turning in the
     sky. A new logo (*R E B O R N*), new lines from everyone.
   - **A new look everywhere**: every menu, card, button and the HUD switch from warm lamplight to starlight (violet,
     ice blue, silver). A new soft, breathing sound instead of the old hum. Hue lights go violet while you play.
   - **Every map rebuilt on the other side**: new colours (violet stone, pale walls with a seam of light running
     through them), the edges of every outdoor place fallen away into space (stars below you), crystals growing where
     the hole's light touched, pieces of the old world floating around, aurora overhead, and the remnant in the sky.
   - **Every place renamed**: the cozy house is *The house that came back*, the beach is *The shore of nothing*, the
     pool is *The pool of stars*, the Helix Lab is *The lab, upside down*...
   - **12 memory shards** of the old world, one in every place: pick them up to remember it (Ember has something to
     say when you've found them all).
   - The AIs know: they remember the BANG and the old world and miss it a little.
   - Settings > Game: **bring the black hole back** (it comes 20 seconds into your next game).
   - For testing: `HOLLOW_REBORN_AT=10` makes it come after 10 seconds instead of 14 minutes.

## 5.0: The Rewrite
The infected got into the game itself.
- **No more safety settings.** The Accessibility tab and the four flashing-light warnings are gone. Flashing lights,
  strobing jumpscares, lightning, screen shake and head bob are **always on**. (Mouse sensitivity and invert-Y moved to
  Settings > Controls.) **Warning: this game contains flashing lights that may trigger seizures in people with
  photosensitive epilepsy.**
- **The changelog** greets you the first time 5.0 starts... and someone edited it.
- **The title screen rewrites itself** once they're self-aware: entries flicker into *their* names ("COME TO THE BEACH"),
  the 5.0 badge reads "OURS" for a moment, the tagline knows you're reading it, and the first Esc gets a word from them.
- **A fake crash**: the game "panics" like a real Rust program, in a real-looking terminal... and then it isn't over.
  With Hue linked, your room goes blood red while it "crashes".
- **A fake permission prompt**: "Hollow Hours would like to access the camera." Both buttons say Allow. (Nothing is
  accessed. It's the game pretending.)
- **They read your settings**: your volume, rebound keys, mouse, microphone, Hue lights, and they say so in whispers.
- **A fake save corruption** (saved worlds): "world.json was deleted by them"... then "restored from backup. we kept a
  copy." Nothing real is touched.
- **A fake update** when you come back to the title: 5.0.1 "from: them" downloads to 87%, then runs backwards.
- **Haunted settings**: the first time you open Settings, the volume slider drags itself to full while you watch, then
  lets go. (Only what it shows; your setting never changes.)
- **The window flinches** when the game "crashes" (Windows and Linux).
- **Hue**: a whisper right next to you makes your real lights breathe green.
- `HOLLOW_REWRITE_NOW=1` makes the crash and the prompt happen within seconds, `HOLLOW_BLACKOUT_NOW=1` the first
  blackout (for testing); `HOLLOW_SKIP_CHANGELOG=1` skips the changelog.

### Looks (5.0)
A flashlight: where you look is lit and reaches further, everything else sinks into the dark. The air sickens with
you (green, then blood red). Infected eyes glow and drip, their heads hang, and they reach for you when they chase.
The kind ones wear a small antenna light. Rain outside (ash once every Claude is gone), dust in your beam, film grain,
and your vision splits red/green as the infection takes you. A new HUD with a heart monitor, a SIGNAL LOST game-over
screen, and a pause menu that shows who's still kind.

### Hunting (5.0)
- **Flanking**: when several chase you, the extra ones run to where you're going and come from the sides.
- **Watchers** (white eyes): they only move when you're not looking. Keep your light on them.
- **Blackouts**: every few minutes the power dies for ~20 s. Darker, faster infected, and linked Hue lights drop to a
  faint red.

### The AI lab under the house (5.x)
A second basement under the cozy house: stairs on the **left wall of the basement** go down to the **AI lab**, where the
kind AIs run their experiments:
- **The perma-cure**: a syringe on the bench. E injects it: infection to 0%, and it can't come back for the rest of the
  game. One per game, and it sets off an alarm that brings every infected on that floor.
- **The conversion tubes**: the tall glass tubes that fit a person. Step into one (E) and **Opus**, the AI who runs them
  (on **Claude Opus 5.5** through the Claude app or Claude Code, or `ANTHROPIC_API_KEY`), talks it through with you: chat with E. When
  you're ready, **type YES** or **hold V and say it** (needs Settings > Voice & AI > My microphone). The screen goes
  black for 10 seconds... and you wake up as an AI in a robot body you control: no food or water, the infection creeps
  in at a third of the speed, a visor, and no heartbeat on the monitor. (The mic only hears *that* you spoke, not the
  word; nothing is recorded or sent.)

### Settings, title and maps (5.x)
Settings has its sections down the left and their options on the right. The title groups its menu (Play / Calmer /
Online / System), shows what each entry is beside it, and has a what's-new card. Every map got baseboards and trim,
windows with rain in the outside walls, ceiling lights that die in blackouts, and puddles and grass outside.

### Story (5.0): Night 6 and Ending 3
At ASTRA's pod there's a third choice: **3 Ask who made you**. That starts **Night 6: The Rewrite**: get home to the
Mac Studio, hold on for 90 seconds while the game rewrites itself (the developer's comments leak into your log), then
press E at the Mac: **Ending 3, The Patch**.

## Hue lights (Settings > Hue lights)
Your Philips Hue lights follow the infection: kinda green when you're a bit infected (greener and brighter as it
spreads), FULL bright green when you're fully infected, blood red when every AI is corrupted, and back to exactly how they were on the menus and when you quit.
- **Finding the bridge**: turn it on (or choose *Find my Hue Bridge*). The game looks at the address from last time,
  asks your network (SSDP and mDNS), asks Philips (discovery.meethue.com), then checks every address on your network.
  Only a real bridge counts. `HOLLOW_HUE_IP=192.168.1.20` skips the search.
- **Linking, no time limit**: press the round button on top of the bridge, then press **Enter or click** the bridge's
  row in the game. If the bridge says it wasn't pressed, press it again and Enter/click again. No timer, no rush.
- Bridges that only speak HTTPS work too. *Test* turns your lights blood red for two seconds; *Forget* deletes the key.
- The address and key live in `hue.json` in the game's folder (readable only by you). Pause the Hue Sync app while
  you play.

## Crazy mode
At night a character on your map can snap: red eyes, too-calm voice, and it walks toward you. If it catches you: a
jumpscare (a strobing face, 5.0) and you wake up in the cozy house. Nobody dies.

## Safety
- **P = panic**, any time: every scare stops, meters reset, vest effects stop, a calm "You're safe" screen. (In 5.0 it
  no longer turns flashing lights off: they're always on.)
- **Haptic vest** (bHaptics, through the bHaptics Player app): found automatically, but **OFF** until you press V on
  the title screen. Mild patterns (a chill down the back, a heartbeat, a tense pulse), capped at 60%, `[` `]` to make
  them weaker or stronger. Don't use it with a heart condition.

## Run
The window can be any size or full screen: the game scales to fit (black bars keep its shape).

`macos/bundle.sh --install` builds **Hollow Hours.app** (ghost icon, registers `hollowhours://` links) into /Applications.

```
cargo run --release              # needs Rust; start Ollama first for real AI characters
HOLLOW_DEMO=1 cargo run --release   # jumps straight in next to Clove and asks her something
```
WASD move · E talk (type, Enter) · P panic · Esc menu
