# Telling Dogear where you are

Dogear works with any app as it is. An app can also tell it more, and then each note keeps what the app said at the moment
the shortcut was pressed: the level, the position, the camera, the git branch and the end of the log. It can also take you
back to where you made a note, and run the commands of a test plan for you.

## What the app does

While it runs, it keeps one small JSON file up to date:

    %USERPROFILE%\Dogear\.live\<its process id>.json

- **The place never changes.** It's in the signed-in user's own folder, even if the notes are kept somewhere else. Ask
  Windows for that folder.
- **Twice a second** is enough. Dogear ignores a file that hasn't been written for 10 seconds, so write it even when nothing
  changed.
- **Write it whole:** write to another name in the same folder, then move it over the old one.
- **Write it as UTF-8.** Paths can have spaces and any letters in them.
- **Only if `%USERPROFILE%\Dogear` exists.** Dogear makes it when it starts. Make `.live` inside it if it isn't there.
- **Delete it** when the app closes.
- If anything fails, carry on without it.

If something in it can't be read, the note is still saved, and says what's missing and why. Dogear reads the paths again for
every note, so the app can be moved.

## What's in it

Everything is optional. The file can be up to 64 KB. With `version`, `commit` or `builtAt`, Claude is asked to check
whether the problem was already fixed in a newer build before changing anything.

| Name | What it is |
| --- | --- |
| `log` | The full path of the log this process writes. Dogear keeps its last 300 lines in the note, as `log.txt` |
| `folder` | The full path of the project's folder, or one inside it. Dogear reads which git branch it's on, and tells your AI how git is there if it asks |
| `version` | The version of the running build, as text in the app's own way of writing it, like `0.4.12` |
| `commit` | The full hash of the commit the running build was made from, not where the branch is now |
| `builtAt` | When that build was made, with the time zone, like `2026-12-24T17:40:00+02:00` |
| `area` | The name of the place you're in, as a person would say it, like `Harbour`. In the small box, the wiki's pages with that name after `Where:` come first |
| `level` | The level, map or page that's open |
| `position` | Where that is, as `x`, `y` and `z` |
| `goThere` | The command that brings you back here, as you'd type it in the app's own console. One line |
| `takesYouThere` | `true` if the app can take you back by itself, as described below |
| `went` | How that went the last time |
| `runsCommands` | The first words of the commands that the app runs for you, like `["day", "shop"]`, as described below |
| `ran` | How the last one went, and what it said |
| `lookingAt` | What you're looking at. Dogear shows its `name`, like `Street lamp` |
| `weather` | In a word, like `rain` |
| `timeOfDay` | The time in the game, like `18:40` |
| `framesPerSecond` | How many pictures the app draws in a second, as an average of the last second |
| `longestFrameMs` | The longest one of the last 10 seconds, in milliseconds. A stutter is over by the time you press the shortcut |
| `frameMs`, `gameMs`, `drawMs`, `gpuMs` | How many milliseconds a whole frame took, and in it the game's own code, the drawing on the processor and the graphics card. Averages of the last second. In Unreal they're the Frame, Game, Draw and GPU of `stat unit` |
| `inFront` | `false` while another window has the keyboard, and for a second after, as described below |
| Anything else | Kept in the note as it is, under `place`, and shown to Claude |

With `version`, Claude can say which version has a fix, and Dogear warns when the running one is older. It can only compare
versions made of numbers and dots. For any others it shows both.

Dogear also remembers the `version`, `commit` and `builtAt` of the build that ran last, and when that was. Your AI can ask for
that, so that you don't have to say whether you've built.

The open note shows most of this. The notebook can also filter the notes by it, and put them in groups. That works for
anything else that's a short text too, or that has a short `name`. Write the same thing the same way each time, because each
spelling is a group of its own. Leave out what isn't known. In a menu, for example, there's no `goThere`.

A game could say:

```json
{
  "log": "D:\\Projects\\my-game\\Saved\\Logs\\MyGame.log",
  "folder": "D:\\Projects\\my-game",
  "version": "0.4.12",
  "commit": "3f9c2b7e1d4a5068b9c7d2e1f0a3b4c5d6e7f809",
  "builtAt": "2026-12-24T17:40:00+02:00",
  "area": "Harbour",
  "level": "Town",
  "position": { "x": 1204.5, "y": -310.0, "z": 92.1 },
  "camera": { "x": 1204.5, "y": -310.0, "z": 156.1, "pitch": -4.0, "yaw": 87.5, "roll": 0.0 },
  "goThere": "go 1204.5 -310 92.1 87.5 -4",
  "takesYouThere": true,
  "runsCommands": ["day", "weather", "shop"],
  "lookingAt": { "name": "Street lamp" },
  "timeOfDay": "18:40",
  "weather": "rain",
  "framesPerSecond": 61.7,
  "longestFrameMs": 48,
  "frameMs": 16.2,
  "gameMs": 9.8,
  "drawMs": 7.1,
  "gpuMs": 15.6,
  "inFront": true
}
```

## How fast it runs

Dogear saves the numbers from `framesPerSecond` to `gpuMs` with every note and every picture of a test plan's step. Your AI
gets them with the note and with the results of the plan. It can compare two of them that way, so write each as a plain number
and leave out what isn't known. Never write 0 for it.

In a [test run](test-cases.md#a-test-run-without-you) Dogear reads `framesPerSecond` twice a second, and keeps the average and the
slowest second of each step.

An app can slow down while another window has the keyboard. Unreal's editor draws only a few pictures a second then, unless
**Use Less CPU when in Background** is off in its preferences, under Performance. Dogear's small box takes the keyboard too. So
say in `inFront` whether the numbers can be trusted:

- `false` while another window has the keyboard, and for a second after, because the averages are of the last second.
- `true` otherwise.
- Don't count the frames from while it was `false` in `longestFrameMs`.

With `false`, your AI is told not to trust the numbers, and the open note doesn't call the app slow. If the app doesn't say
it, Dogear only knows about the small box: a note that you begin in there, after doing something in the app from there, says
so too.

## Go there

A note can have the button **Go there**, which puts you back where you made it. It's for checking a fix without looking
for the spot again. A step of a test plan has it too, if it checks a note or has a place of its own (`There:` in
`test-plans.md`). Only you can press it. An AI can't, and there's no MCP tool for it.

The button only shows while an app is running whose live file says `takesYouThere`. Otherwise a note with `goThere` has the
button **Copy spot**, and you paste the command in the app's console. With `takesYouThere`, the app does it by itself:

1. You press the button, and Dogear writes a file beside the live file:

       %USERPROFILE%\Dogear\.live\<the app's process id>.go.json

   ```json
   { "id": "1766662545123", "place": { "goThere": "go 1204.5 -310 92.1 87.5 -4", "position": { "x": 1204.5, "y": -310.0, "z": 92.1 } } }
   ```

   `place` is everything the app said when the note was made, apart from what it does for you and how that went. For the
   place of a step it only has `goThere`, like `{ "goThere": "go 1204.5 -310 92.1 87.5 -4" }`. So the numbers have to be read
   from that if there's no `position`, and what isn't in it stays as it is.
2. The app looks for that file twice a second, reads it and deletes it. If the file is more than 10 seconds old, it only
   deletes it.
3. The app takes you there. It can bring back more of what `place` says, like the weather. Leave out what would change
   something you've saved.
4. The app adds how it went to its live file, and leaves it there until the next time:

   ```json
   "went": { "id": "1766662545123", "problem": "" }
   ```

   `id` is the one it was given. If it couldn't, `problem` says why in a short sentence, like `You're in the main menu.` or
   `The game is still loading.` Dogear shows any text that's there as it is, up to 200 characters.
5. Dogear puts the app in front. If a step has more to do, the small box stays over the app and keeps the keyboard, so
   it has to work while the app isn't in front.

Dogear waits 10 seconds for the answer. Then it deletes its file, and says that the app didn't answer. So answer as soon as
you've moved, and don't wait until everything around has loaded.

**Use the values in the file, and never run its text.** Read the numbers, also the ones in `goThere`, check that they're
numbers, and call the app's own code with them. Any program on the computer can write that file, so a command in it could be
anything. Leave all of this out of the builds that other people get.

**A place can have a name instead,** like `go baker`, for someone who walks around. The app gets that as a command, in the way
that's described below, and finds them where they are at that moment. For that it has to have `go` in its `runsCommands`. If it
doesn't, the button is **Copy spot**.

## Running a command

A step of a test plan can have commands for the app's own console, like `day 14:30`. In the small box, each has a number, and
in the notebook, each is a button. Pressing it copies the command, and you paste it in the console. If the app says that it
runs the command, pressing it runs it in the app instead. The small box or the notebook stays where it is, so you can go on
with the next one. Only you can press one. An AI can't, and there's no MCP tool for it.

A button on a page of the [wiki](wiki.md) can have several commands. Dogear asks the app for one after another, and stops at
the first that it can't run. It copies none of them.

The app says so with `runsCommands` in its live file: the first word of each command that it runs. With `["day", "shop"]`,
`day 14:30` and `shop open` run, and everything else is copied. Capital letters make no difference. Leave `runsCommands` out
while the app can't run any, like before the game has started, and Dogear copies them all. The rest works as with **Go
there**, with other files:

1. You press the number or the button, and Dogear writes a file beside the live file:

       %USERPROFILE%\Dogear\.live\<the app's process id>.run.json

   ```json
   { "id": "1766662545123", "command": "day 14:30" }
   ```
   A button in the wiki can ask first whether you're sure, for something that can't be undone. So can a step of a test plan
   before a test run starts, with `Sure:`. Dogear also asks at every command of a step with the word `reset` in it, like `mill
   reset`. If you said yes, there's also `"sure": true` beside `command`, so the app needn't ask again. An app that never asks
   can ignore it.
2. The app looks for that file twice a second, reads it and deletes it. If the file is more than 10 seconds old, it only
   deletes it.
3. The app runs the command. The small box or the notebook has the keyboard meanwhile, so it has to work while the app
   isn't in front.
4. The app adds how it went to its live file, and leaves it there until the next time:

   ```json
   "ran": { "id": "1766662545123", "problem": "" }
   ```

   `id` is the one it was given. If it couldn't, `problem` says why in a short sentence, like `You're in the main menu.` or
   `There's no time 27:00.` Dogear shows it, and copies the command, so that you can paste it. If a command only works typed
   in the console, say that: `It only works in the console.`

Dogear waits 10 seconds for the answer. Then it deletes its file, and says that the app didn't answer. So answer as soon as the
command has started, and don't wait until all of its work is done. Dogear asks for one command at a time.

In a [test run](test-cases.md#a-test-run-without-you) Dogear presses them for you, one after another, and the app is in front. It
waits up to 15 seconds there, for an app that's loading. It films each step, and keeps what the app writes to `log` meanwhile.
So write there what went wrong, as in `Error: No place for stall 7`.

**If a command says something, give that to Dogear too,** in `said`. A step of a test plan or a test case can have a `Check:`: a
command, and what it should say. Dogear compares the two, and shows whether it's right:

```json
"ran": { "id": "1766662545123", "problem": "", "said": "3" }
```

- `said` is what you'd read in the console, up to 2,000 characters. It can be a text, a number, or `true` or `false`.
- Give only the answer: `3`, and not `You have 3 loaves`. A `Check:` has to have the same words.
- Put it in at the same moment as `id`, so wait for the answer before you write that the command ran. It has to be there within
  the 10 seconds.
- For a `Wait until:` the answer is `yes` or `no`, or `true` or `false`. Dogear asks again every second until it's yes, so the
  command has to be quick and change nothing.
- A `Write down:` keeps the answer as it is.
- Leave it out for a command that says nothing. If a `Check:` has one like that, Dogear says that it didn't say what came of it.
- If it can't be answered, say why in `problem`, like `There's no stall 7.` Don't put that in `said`, as Dogear would compare it
  and call it wrong.
- A few commands that only ask are worth adding for this, like how many of a thing you have, where a quest is, or whether a shop
  is open. They should change nothing.

### Your story during a test run

A test run changes things in the app: it starts quests over, moves you and spends what you have. An app with a story can put
yours aside before that, and bring it back afterwards. It says so with `story` in its `runsCommands`. Then Dogear gives it these
commands by itself, in the same file as any other, and you see them before you start the run:

- **`story keep`, before the first step.** The app puts your story aside, as it is now. If it can't, it says why in `problem`.
  Then the run doesn't start, and you read the reason.
- **`story back`, after the last step,** and also if you stopped the run or something went wrong. The app brings your story back.
  Answer as soon as that has begun, and leave `runsCommands` out until everything is open again. Dogear waits for that, for up
  to 2 minutes, before it says that the run is over.
- **`story is kept`, when Dogear first sees the app.** It only asks, and the app says `yes` or `no` in `said`. If the app or
  Dogear was closed in the middle of a run, your story is still aside. The notebook then opens and offers to bring it back.

The app has 15 seconds to answer each. Keep what you put aside on the disk, so that it's still there after the app was closed. If
there's nothing to bring back, answer `story back` with a `problem` that has the words `no test run`, like `There's no test run
on.` Dogear then knows that nothing is missing.

If the app doesn't have `story`, Dogear says before each run that what it changes stays changed, and asks whether to start. An
app with nothing to keep can have it too, and only answer.

**Only run commands from a list of your own.** Any program on the computer can write that file. So never give its text to the
engine's console, a terminal or anything else that runs whatever it's given. Split it into words and look the first one up in
the list that `runsCommands` is made from. Check the rest as you'd check what someone typed, and call the app's own code. Leave
out commands that delete something, open files or close the app. Leave all of this out of the builds that other people get.
