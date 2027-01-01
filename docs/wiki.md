# Writing a page for the wiki

A project can have a wiki in Dogear: pages about how its app works. A test plan is for checking one build, once. A page stays.
It says what a quest, a mechanic, a person or a place in the app is and how it works, and has buttons to try it. Nothing on a
page can be ticked, and a page is never done.

An AI writes the pages, with the tools of Dogear's connector:

- `send_pages` sends one or many. Each is saved by itself. If there's a mistake in one, the answer says in which page and on
  which line, and the others are saved. A page with the same `Page:` name takes the place of the old one, and keeps its
  notes and test plans.
- `change_page` changes single things in a page, like its version, its pictures or one section.
- `list_pages` gives every page with its notes to do, the links to pages that aren't there yet, and the dead ends.
- `read_page` gives a page as it was sent, with its notes and test plans.
- `remove_page` puts a page in the archive. Only you can delete one.

## What a page looks like

```markdown
# Lamp oil
Page: lamp-oil
Kind: Things to make
Version: 0.4.12
Where: Town square, The mill
Changed: Tom buys oil in the rain, too
Picture: light.jpg: The lamp by the bakery, filled

You press lamp oil from sunflower seeds at the mill. A lamp burns for three nights on one bottle.

## How you come across it
The first lamp goes out on your second night. [[ana|Ana]] stands under it and asks who's looking after them now.

## How it goes
- Fill a sack with sunflower seeds [id: seeds]
There: `go sunflowers`
See: The sack gets fuller with each flower
- Press them at the mill [id: press]
There: `go mill press`
See: Golden oil runs into the bottle

## Quick actions
- Go to the mill
There: `go mill press`
- Skip to a full bottle
There: `go mill press`
Do: `oil sack`
Do: `oil press`
- Put every lamp out
Sure: All the lamps you lit go dark. Put them out?
Do: `lamps out`

## Leads to
- [[tom]]: he buys what you don't need
```

Only the title, `Page:` and `Kind:` have to be there.

- **`Page:`** is the page's own name. It never changes, as links, notes and test plans go by it. It has small letters, numbers
  and dashes.
- **`Kind:`** is what the page is grouped by, in the project's own words.
- **`Version:`** is the version of the app that the page is about. If you're running an older one, the page says that its
  buttons may not work there yet.
- **`Where:`** has the places it's about, with commas between them. If the app says where you are with `area` in its
  [live file](telling-dogear.md#whats-in-it), the small box shows the pages with that name first.
- **`Changed:`** says what's different now. Only other words than before mark the page as changed, so a typo can be mended
  quietly. The answer then lists the page's [test cases](test-cases.md), for the AI to mark the ones that the change touches with
  `test_again`. Dogear marks none by itself.
- **`Picture:`** is the name of a picture and, after a colon, what it shows. `send_files` gives the names. A page can have
  up to 12.

What's under the title says what it is, in a few sentences. The headings after that are free, except for three:

- **How it goes** has steps, with the same lines as in a [test plan](test-plans.md). **Test this** makes a test plan of them.
- **Quick actions** has the buttons, at most nine. Each is a name with lines under it, which one press does in order.
  `There:` goes to a place, and `Do:` has one of the app's own commands. The next line waits until the app has done the one
  before. It stops at the first that the app can't do, and says why. With `Sure:`, Dogear asks that first, and you say Yes or
  No. [Telling Dogear where you are](telling-dogear.md#running-a-command) says what the app has to do for it.
- **Leads to** says what comes after it. A page without it is a dead end, and the list can show only those.

`[[lamp-oil]]` or `[[lamp-oil|the oil]]` in any text is a link to that page. If the page isn't there yet, that's not a mistake:
the link says "not written yet".

## In Dogear

- The wiki is in the sidebar once a project has a page. Type to find one, in the titles and in all of the text.
- **Alt+X** shows it over the app, and you can choose another shortcut in the settings, under **Making a note**. **T** goes to
  the page's place, **1** to **9** are its buttons, **W** begins a note about it, **/** finds another page, and **←** goes back.
- A page that's new, or has changed since you opened it, says so in the list, and at its top. Opening it takes that away.
- A note you make with a page open belongs to it. You can choose another page for it, or none: with **Alt+X** in the note
  box, or with **Change** in the notebook.
- A page shows its [test cases](test-cases.md) under its text, with how each one stands and the version it last worked in. You can
  test them from there. **No test cases** in the list shows the pages that have none.
- A test plan can be about a page too, with `Page: lamp-oil` under its title, and so can one step, with `[page: lamp-oil]`. The
  page lists its test plans, with the version each was tested on and what was wrong.
