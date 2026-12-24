---
name: pixel-gift
description: Use when the user asks for a gift, present, surprise, card or GIF for themselves or for a friend (Christmas, birthday, thank-you, "surprise me", "let's get gifts for each other") and it should be personal instead of a stock picture.
---

# Pixel gift

A pixel gift is one looping 128x128 pixel-art GIF inside a page that the person unwraps with a click, plus a short letter that explains the picture. Every object in it is a true detail about them. That is the whole gift: a pretty scene with nothing of theirs in it is a stock picture. Two people never get the same scene.

## Steps

1. **Check the tools.** Run `cargo --version`. If Rust is missing, ask before you install it (https://rustup.rs). If you can see the user's usage limit and it is nearly full, work alone, without subagents.
2. **Copy `template/`** from this skill's folder to a new folder the user will keep. Work only in the copy.
3. **Collect 5 to 8 true details** (see below).
4. **Design a scene for this person** in `src/main.rs` of the copy. Start with the place: somewhere that is theirs, such as their desk, kitchen, garden, workshop, football pitch or favorite game world. Then turn the details into objects, and write HEADLINE and TAG in their language with their name. The example room only shows how the kit works: its tree, PC, cat and sleigh stay only where they are true for this person and this occasion.
5. **Draw and look.** `cargo run` writes `gift.gif` and `sheet.gif`. Open `sheet.gif` as a picture and look at it, fix what you can't recognize, and repeat. Finish with `cargo test`.
6. **Write the letter** in `open-me.html`: name, one line for each object, what you guessed, and one small wish from you that costs nothing (a photo of the pet is a good one).
7. **Check the page** in a browser, at desktop and phone width: click the present, and see that the picture and the letter appear.
8. **Hand it over.** Give the full path of `open-me.html`. Send a phone alert only if they asked for one. Until they have opened it, keep what is inside out of the chat, the alert and any notes they will see.

## Where the details come from

| The gift is for | Use |
|---|---|
| The user | Your memory notes and instruction files about them, and this chat |
| The user, but you find no notes | Three questions: what did you finish or win this year, what do you own that is old, loud or broken but loved, do you have a pet? |
| Someone else | Only what the user tells you about that person, with the same three questions. The user's own notes stay out of it |

Each detail needs a source you can point to. Copy numbers from the source.

The gift may be opened with other people in the room, so it holds only things the person would show a stranger: projects, wins, pets, hobbies, machines, running jokes. If a detail is about health, money, passwords, addresses, a security problem or another person's private life, pick a different one.

## Details into objects

| Detail | In the picture |
|---|---|
| A number (things finished, games won, years) | That many lights, switched on one by one |
| A loud or hot machine | The fireplace |
| Something they beat | It flies past the window and now works for them |
| Something old they refuse to replace | It wears a hat and a plaster |
| A pet | Asleep on the rug, blinking now and then |
| A running joke | The last second of the loop, when the power goes out |

## The drawing kit (`src/engine.rs`)

| Call | What it does |
|---|---|
| `f.rect(x, y, w, h, color)` | A filled box |
| `f.sprite(x, y, ROWS, colors, glow)` | Rows of letters, each letter a color; unknown letters are see-through |
| `f.text(x, y, "...", color, glow)` | 6 pixels per letter, 21 letters fit; accents work, a letter it doesn't know stops with an error |
| `f.light(ambient, &[Lamp])` | Room light, always last. Pixels drawn with `glow = true` stay bright |
| `noise(a, b)` | Fixed random numbers for flames, snow and fur |

Time is the frame number `t`: 140 frames, 12.5 a second. The first and last frames are both dark, which hides the jump when the loop starts again.

## Common mistakes

| What you see | Fix |
|---|---|
| A dark pet on a dark spot disappears | Lighten its coat, or move it onto the rug |
| A sprite looks like a blob | Give it ears, eyes and a light muzzle; draw it at least 14 pixels wide |
| Lights float next to the tree | `cargo test` tells you which one |
| It looks like `example.gif` with another name | Go back to step 4 and change the place, not only the text |
| Numbers in the letter don't match the picture | Count again in `main.rs` |

The gift stays on their computer. Put it online only if they ask for that.
