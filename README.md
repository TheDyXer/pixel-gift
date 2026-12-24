# pixel-gift

A skill for Claude Code. Ask Claude for a present, and it draws you a small pixel-art GIF about your own life, wrapped in a page that you open with a click.

<img src="example.gif" width="384" alt="Pixel art living room on Christmas Eve: a PC burning like a fireplace, a tree with lights, a cat on a rug and a sleigh in the window">

This picture is only the example. **Every gift is custom:** Claude designs a new scene for each person, with your place, your pets, your projects and your old laptop with a plaster on it.

## Just run this

You need [Claude Code](https://claude.com/claude-code) and [Rust](https://rustup.rs). Paste this line into a terminal, on Windows, macOS or Linux:

```
claude "Clone https://github.com/TheDyXer/pixel-gift into the folder .claude/skills/pixel-gift in my home folder, or update it if it is already there. Then read its SKILL.md and follow it to make me a surprise gift about my own life. Make it custom for me: use what you know about my projects, pets, hobbies and machines, and design a new scene instead of reusing the example room. If you know too little about me, ask me a few questions first. If Rust or git is missing, ask me before you install it. Do not tell me what is in the gift. Only tell me when it is ready and which file to open."
```

Is Claude Code already open? Then paste only the text between the quotes.

For a friend's gift, change "make me a surprise gift about my own life" to "make a surprise gift for my friend", and Claude asks you about them.

## Install it by hand

Windows (PowerShell):

```powershell
git clone https://github.com/TheDyXer/pixel-gift "$HOME\.claude\skills\pixel-gift"
```

macOS and Linux:

```bash
git clone https://github.com/TheDyXer/pixel-gift ~/.claude/skills/pixel-gift
```

Then start a new Claude Code session.

## Use it again

Once it is installed, write something like this:

> let's get gifts for each other! surprise me!

Or for somebody else:

> make a pixel gift for my friend's birthday

Claude uses what it already knows about you from its memory notes. If it knows nothing, or the gift is for a friend, it asks a few questions first. The gift is made on your own computer, and Claude is told not to put it online unless you ask.

## Without Claude

`template/` is a normal Rust program. Change `src/main.rs`, run `cargo run` in that folder, and open `open-me.html`.

## License

MIT
