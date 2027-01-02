# Writing test cases

A test case says what has to work in every version of an app. A [test plan](test-plans.md) is for what was just built, and
it's done once it's tested. A test case stays for good. You test it again whenever you like, so you find out when something
that used to work is broken.

An AI writes them, with the tools of Dogear's connector:

- `send_cases` sends one or many. Each is saved by itself. If there's a mistake in one, the answer says in which one and on
  which line, and the others are saved. One with the same `Case:` name takes the place of the old one, and keeps its history.
- `send_cases` can also take steps from a test plan, with `from_plan`. What you answered at them is then the first time in
  the test case's history.
- `label_cases` changes their labels. The ones you chose yourself stay as they are.
- `test_again` marks the ones that a change touches, with the reason. Without a reason it takes the mark away.
- `list_cases` lists them, all or by their labels, how they stand, or the version they last worked in.
- `read_case` gives one with its whole history.
- `remove_case` takes one out of use, with its history. Only you can delete one.
- `read_run` says what happened in a [test run](#a-test-run-without-you), with pictures of each step's film.

None of them can say that a test case passed, and none can start testing one.

## What a test case looks like

```markdown
# Buy a loaf from the baker
Case: buy-a-loaf
Type: Quest
Part: Shops
About: Ana
Page: bakery, ana

She only sells it in the morning.

- Go to the bakery [id: there]
  There: `go bakery`
- Buy a loaf [id: buy]
  Do: Empty your bag: `bag clear`
  Do: Make it morning: `day 09:00`
  See: Ana wraps it and says what it costs
  Check: `bag count bread`: 1
```

- **`Case:`** is its own name. It never changes, as its history goes by it. It has small letters, numbers and dashes.
- **`Type:`** is what kind of thing it tests, in the project's own words: Quest, Interaction, Look, Movement. Use the ones
  that are there, and send a new one in `new_types` only if none fits.
- **`Part:`** is the part of the app. The notes have the same parts.
- **`About:`** is the person or place it's about. Leave it out if there's none.
- **`Page:`** has the pages of the [wiki](wiki.md) that say how it should work, with commas between them, at most 6. It has
  to be there once the project has a wiki.

Under that you can say what it's about in a few sentences. Then come its steps, at most 30. They have the same lines as in a
[test plan](test-plans.md#whats-in-it), but for the ones that are about a single build: no `Stop:`, `Ask:`, `Commit:`,
`[note: …]` or `[again: …]`.

- **Start from nothing.** Say how to get there and how to set things up, with commands where there are any. It's tested in
  any version, alone or among others, and any number of times.
- **One test case is one thing** that works or doesn't. Several short ones say more than a long one.
- **Add a `Check:`** where the app knows the answer better than you can see it. It's a command that only asks, and what it
  should say, or `at least 3`, `at most 5` or `one of rain, snow`. [Running a
  command](telling-dogear.md#running-a-command) says what the app has to do for it.
- **Give each step an `[id: …]`,** so that it's still the same one when its words change.
- **Leave as little as you can to the hands.** A step that has all of its commands and places can also be done in a
  [test run](#a-test-run-without-you). `Wait:` with a time, like `Wait: 10 s`, gives the app that long before the next one.
  ``Wait until: `door is open bakery`, 2 min`` is better if the app can tell when it's ready.
- **Say what it undoes.** If its commands start a quest over, give the step a `Sure:` with a question. You're asked once, before a
  run starts. A command with the word `reset` in it is asked about without that too, and also when you press it yourself.
  [Writing a test plan](test-plans.md#whats-in-it) has that line, and also `Write down:` and `Repeat:`.

## How one stands

That comes from its results, and nobody writes it:

- **Never tested.**
- **Passed:** every step was fine the last time.
- **Failed:** a step was wrong the last time. It says what was wrong, with your notes.
- **Test again:** something changed since. An AI said so with `test_again`, you marked it yourself, or the notes about what
  was wrong are ready to check.

Each time is kept with the version of the app, the date, what was wrong and the notes you made. A test case that's written
differently keeps all of it.

## In Dogear

- **Test cases** is in the menu once a project has one. They're in a table, which you can group, sort and filter by type,
  part, person or place, page of the wiki, how they stand, and the version they last worked in.
- **Test these** makes a test plan of the ones in the table, or of the ones you ticked. So for a new version, choose the type
  Quest and press it. From there on it's like any other plan: the small box, the commands, the pictures and the notes.
- Open one to see its steps, its labels and its history. You can change each label there, and the AI then leaves that one
  alone.
- **Mark to test again** is there too, if you changed something yourself.
- Its pages of the wiki are beside it, so you can read how it should work. A page shows its test cases under the text, and
  can start them.
- Group them by **Wiki page** to see which pages have no test cases.

## A test run without you

Dogear can go through test cases by itself, in the running app, and film each step. Afterwards you look at the films and say
what passed. It works for any test plan, if the app [runs commands](telling-dogear.md#running-a-command) or [goes to
places](telling-dogear.md#go-there).

1. Tick the test cases and press **Run without you**. In a test plan it's behind the button with three dots, as **Run the whole
   plan without you**. You see every command that Dogear will give the app, and what's yours to do.
2. Press **Start the run**, and leave the app in front. Nothing starts before that, and an AI can't press it. If steps undo
   something of yours, like a quest, Dogear first asks you once for all of them, and starts when you say yes. It also asks if the
   app can't keep your story safe. A line over the app says which step it's at. Your shortcut for the test plan stops it, which
   is Alt+A if you haven't changed it.
3. Once it's over, Dogear shows a picture of each step. Open one to play its film, and to say how the step went. The steps that
   were left for you are in a list under that.

**Only the step you're on:** choose **Run this step without you** behind the button with three dots. You stay on the step, and the
lines that Dogear leaves out are dimmed. Press **Start**, and the film is there once it's done. The films of the other steps stay.

**From the small box:** press **A** at a step, then **Enter**. It's the same run of only that step, and you stay in the app. Your
shortcut for the test plan stops it.

**While it goes on,** the notebook and the small box show which line it's at, what's done, and how long a wait still takes. If you
started it in the notebook, the line over the app shows it. None of that is in the films.

**When it's over,** Dogear says so at the step: what it did, what it left for you, and that Done or Wrong is yours to say. That
stays until you've answered the step.

**Your story stays as it is,** if the app can [put it aside](telling-dogear.md#your-story-during-a-test-run). Dogear has it do that
before the first step, and bring it back after the last. That also happens when you stop the run, or when something goes wrong. If
the app can't put it aside right now, nothing starts, and you read why. If the app or Dogear was closed in the middle, the notebook
offers to bring it back once both are open again.

**What it does at a step:** the commands for the app's own console, the places, and each `Check:`, `Write down:` and `Repeat:`,
one after another. It waits as long as a `Wait:` says, or a few seconds if that has no time. At a `Wait until:` it asks the app
every second and goes on once it says yes, or when the time is over. It leaves out the commands for a terminal, and everything
that needs your hands. It also leaves out the commands that the app [doesn't run for
Dogear](telling-dogear.md#running-a-command), and says so before you start.

**What it keeps of a step:** the film, of its last 45 seconds if it took longer. Also what each command said, and what the app
wrote in its log meanwhile, with the lines that say error. If the app [says how fast it
runs](telling-dogear.md#how-fast-it-runs), the average and the slowest second are with the film, like "58 fps, 31 at the
slowest".

- It goes on after a command that the app refuses, after a wrong answer, and after something that took too long.
- If the app closes, or says nothing for a minute, the run ends there. It says at which step.
- It never marks a step as fine or a test case as passed. You do that.
- Only the last run of a test plan is kept. Another one takes its place, with its films. A run of one step only takes the place
  of that step's film.
- Your AI is told when a run ends, if it waits for you. It reads all of it with `read_run`, also [in the cloud](cloud-copy.md).
  There the films are kept for 30 days.
