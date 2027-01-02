# Testing a project with others

You can invite others to a project. Everyone in it sees the same test plans, notes and films, and can start any test plan.

## Invite someone

1. Set up the [cloud copy](cloud-copy.md), if you haven't. The project is shared through it. Only you need an account at
   Cloudflare.
2. In the notebook, choose the project and open **People**.
3. Type your name, press **Copy the invitation**, and paste the link in any chat.

An invitation works for one person, for 7 days. **Take it back** stops it before that. Make another one for someone else.

## Accept an invitation

1. Open the link. If you don't have Dogear, get it from that page first, and then come back to it.
2. Press **Open Dogear**.
3. Type your name, and choose which app on your PC the project is about. If it isn't open yet, choose it later in the
   settings.
4. Press **Join**. The project's plans and notes come to your PC.

The app you choose is recorded for your notes, like any app you add yourself.

## On an iPhone

Everyone can add their own iPhone, once they've joined on their PC: in their Dogear's settings, under **Your iPhone**. It only
shows the projects that are shared with them, and an invitation alone doesn't let an iPhone in. Whoever shares the projects sees
all the iPhones there, and can take each of them out. Someone who's removed from a project doesn't see it on their iPhone either.
[Dogear on your iPhone](cloud-copy.md#on-your-iphone) says what it can do.

## Who is on a test plan

Press **Start** on a plan's first page, or show its step with the shortcut (Alt+A). You're on it then, and the others can't
answer it, so nobody tests the same thing twice. The page of a round has a label on each plan with who is on it.

- You can read a plan that somebody else is on. **Go to the next free plan** goes on with another one.
- **Hand it back** lets the others go on with your plan. Once a plan is finished and your AI knows how it went, Dogear hands it
  back by itself.
- **Take over** is for a plan that somebody left. Their answers stay, and they see that you took over.
- A note that's tested in somebody else's plan waits for them, also in **Check this**.

A step with a commit, a push, a tag or a merge is only for whoever does git, so that nobody makes the same tag twice. Whoever
shares the project chooses on **People** who that is. The others see the step with that name on it, and **Go on without it**.
It isn't counted for them.

Starting a plan needs the internet, as only the cloud copy knows who was first. Without it you can go on with a plan that
you've started.

## Who tests a plan

Whoever starts a plan first tests it. On its first page you can choose somebody else under **Who tests it**, until there's an
answer in it. Your AI can choose too, when it writes the plan.

- **One person:** the list says that it's for them. Anyone can still start it.
- **Everyone:** it doesn't lock, and each of you answers all of it. That's for what you can see differently, like how a walk
  looks. Once you've answered a step, you see what the others said there. When you're done, the plan says who isn't yet.

When everyone is done, Dogear shows the steps where you don't agree, with what each of you said. Any of you can press **Choose
this one**. Your AI reads all the answers, and which one counts. Someone who joins later doesn't hold up a plan that you've begun.

If a step checks a note, the note goes back to your AI as soon as it's still wrong for one of you.

## Who said what

Every answer, note and "Fixed" says who it's from, when, and which version of the app it was tested in. Your own name is there
as **You**. If somebody answers a step again after a plan was taken over, the earlier answer stays under theirs.

- **Same here** on a note says that you saw it too, so you don't have to write it down again. Press it again to take it back.
- **Home** shows which plan each of the others is on, and says so if their PC doesn't have the newest commits.
- Your AI reads all of that too: who made a note, who saw the same, and who answered which step.

What's from before you shared the project counts as from the one who shares it.

## What everyone sees

- The test plans, the answers to them and how their commands went. What a command printed stays on the PC where it ran.
- The notes, with their pictures, videos and the last 300 lines of the app's log.
- The films your AI sent, and what each of you said about them.
- Everyone's name, when they were there last, which version of the app they ran, and the git branch and commit on their PC.

Your other projects stay yours alone. A test plan can have commands. You see each one first, and it only runs when you press
**Run**.

## Where it's kept

In the cloud copy of whoever shares the project, and what the others add counts in its 9 GB. For a shared project, what's there
is what counts. Everyone's PC has all of it too, so you can go on without the internet. What you do then is sent later. If two
people change the same note, both changes stay.

A fixed note's pictures and videos are deleted there right away, and its words after 30 days.

## Leave, or stop sharing

- **Leave** takes the project off your PC. It goes to the Recycle Bin, and what you answered and noted stays with the others.
- Whoever shares it can **Remove** someone. The project goes to the Recycle Bin on that PC.
- **Stop sharing** makes it yours alone again, with what the others added.
