# Reading your notes from anywhere

Your AI normally reads the notes on your PC. With the cloud copy it can also read and answer them from the cloud, from your
phone, and while your PC is off. Dogear keeps a private copy of the projects you choose in your own Cloudflare account.
Nobody else runs a server for it.

## Set it up

1. Make an account at [Cloudflare](https://dash.cloudflare.com/sign-up), and turn on two-step sign-in.
2. Turn on **R2**, their storage, in the account's menu. It asks for a card, and charges nothing up to 10 GB.
3. In Dogear's settings, go to **Cloud copy** and choose **Set it up**, then **Open Cloudflare**. The page has everything
   filled in. Press **Continue to summary**, then **Create token**, and copy what it shows.
4. Paste it in Dogear and press **Set up**. A new server can take a few minutes before it answers. Then choose which
   projects to copy.
5. **Copy the address** and **Open Claude**. Press **Add**, then **Add custom connector**, and paste the address. Claude opens
   a page that asks for a code: **Copy the code** in Dogear, and paste it there.

Then say "check Dogear" in any chat with Claude, or in a session in the cloud.

## On your iPhone

Dogear itself goes on your iPhone too, as a web page on the Home Screen. It comes from your own server, so there's nothing to get
from the App Store. It needs iOS 17 or newer.

1. In Dogear's settings, go to **Your iPhone** and press **Show the code**.
2. Scan it with the iPhone's camera, and open the link in Safari.
3. Tap **Share**, then **Add to Home Screen**.
4. Open **Dogear** from the Home Screen. If it asks for letters, type the ones under the code.
5. Choose whether it's locked with Face ID.

There you can read your notes with their pictures and videos, mark them **Fixed** or **Still wrong**, and make a new note with a
picture. You can also read your test plans, the wiki and the test cases. Testing a plan, its commands, going to a place in the
app, and the preview films are only on your PC. What you do on the iPhone comes to your PC the next time that's on.

- **Only an iPhone that used a code gets in.** A code lets in one iPhone, within 5 minutes. Anyone else who finds the address
  sees no notes, no names and no pictures.
- **With Face ID on,** it's asked when you come back after 5 minutes, and the server sends nothing until then. The iPhone's
  passcode opens it too.
- **Nothing of your notes is kept on the iPhone,** so it shows nothing without the internet. Only words that you've typed and not
  sent yet stay there, until you send them.
- **To take an iPhone out,** press **Remove** beside it in the settings on your PC. It's told nothing any more from then on. The
  iPhone can also take itself out.
- **The people you [share a project](sharing.md) with** add theirs in their own Dogear. It only sees the projects you share with
  them.

## What leaves your PC

Nothing, until you choose a project. Then its open notes and its test plans:

- what you typed, and what your AI answered,
- the pictures and videos,
- what the app told Dogear about where you were, and the last 300 lines of its log,
- how the commands you ran from a test plan went, with at most 60 lines of what each one printed,
- the words of the wiki's pages, and which ones you've read. Their pictures stay on your PC,
- the test cases, with how each one went every time,
- the last [test run](test-cases.md#a-test-run-without-you) of each test plan: what happened at each step, and for 30 days its
  films and what the app wrote in its log,
- the names of the preview films your AI sent, and whether they look right. The films themselves stay on your PC,
- how the project is on your PC: where its folder is, the git branch and commit there, how far that is from its remote, the
  names of the files you haven't committed (50 at most, and never what's in them), and which version of the app ran last.

Dogear only reads that, every few minutes while it's open. It never pulls, fetches or commits anything.

A note is deleted from the copy once you mark it as fixed. A project you turn off is deleted from it too. A picture or video
that your AI sent, and that's in no note, is deleted after a day.

If you [share a project](sharing.md), its films are copied too, and fixed notes keep their words there for 30 days.

The notes on your PC are always the real ones, except in a project you share: then everyone's PC follows the copy. What your AI does in the cloud comes to Dogear the next time your PC is on. If
you've changed a note since, the answer isn't taken, and your AI has to read the note again. Only you can mark a note as
fixed.

## What it costs

Nothing. Cloudflare gives 10 GB of storage for free, and sending and deleting cost nothing. Dogear stops copying at 9 GB, and
says which notes are waiting. It also counts what it asks of the storage, and stops before that would cost something.
Everything else it uses is on Cloudflare's free plan, which stops instead of charging.

## Who can read it

- The address can't be guessed, and it gives nothing without the code.
- The key from Cloudflare can only change servers and storage in your account, and see its name. Dogear keeps it with your
  Windows passwords, not in a file.
- The links to pictures and videos that your AI gets work for 15 minutes, for anyone who has one. Your iPhone gets none: its
  pictures and videos are only sent to an iPhone that's let in.
- On an iPhone it's only for the ones you let in, until you take them out.
- What your AI reads becomes part of your conversation with it.

## Turn it off

**Turn off and delete the copy** deletes the notes there, the server and its storage. The notes on your PC stay. Uninstalling
Dogear doesn't do this, so turn it off first. You can delete the key at Cloudflare after that, under **My Profile**,
**API Tokens**.
