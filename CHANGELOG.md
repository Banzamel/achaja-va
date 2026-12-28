# Changelog

What changed in each version of Achaja. The newest version is on top; `npm version` moves the
"Unreleased" notes into a version section, and the release workflow publishes that section as the
GitHub release description.

## [Unreleased]

## [0.25.0] - 2026-12-28

- **Windows stand out from the page:** every dialog, section panel and menu opens over a dimmed, blurred pane, on a raised surface with a clear edge and shadow, in both styles, light and dark.
- **Sections beside the menu:** Settings and Tasks take the whole room next to the sections' menu instead of covering half of it, so you can go straight from one section to another; a click beside the panel closes it.
- **Esc closes one thing at a time:** first the dialog, then the section. Leaving Settings with unsaved changes asks first.
- **The Classic style, finished:** the band on top of Start in violet with the mic orb, the greeting and the state in one line, denser surfaces, filled main buttons, readable badges and message links.
- **Easier to read:** the hint and the dictated text while recording in Orzeł (they were white on white), pale secondary text in Classic, code in messages in the light theme, the "in progress" part of the Tasks bar.
- **Small windows work again:** below 1100 px the conversation no longer collapses to a strip; the narrowest windows keep the sections as signs and the close button on the screen.

## [0.24.0] - 2026-12-28

- **The bridge asks, and understands the answer:** when a message from another Achaja needs the user, it is said aloud (or comes as a notification away from the window) as a question that can be answered with yes or no, and the original message goes with it. A plain "yes", typed or spoken, now reaches Claude together with the messages it may refer to. Answers to what you had Achaja ask over the bridge are shown to you as well.
- **Slack, Jira, mail, calendar and bridge messages look like messages:** on the left, with the sender, the time, a link and the text as written, instead of a centred note.
- **Threads:** "Reply in thread" under any message; Achaja answers under it and the main conversation stays as it was.

## [0.23.2] - 2026-12-21

- **Start as a chat:** the command bar (mic, text, Execute) is at the bottom of the conversation; the band on top keeps the greeting, the state and the quick commands.
- **Today as tabs:** Waiting, Calendar, Jira and Mail are tabs of one card instead of a long scroll; each badge shows how many items there are, pulses blue while something is new and turns red when something is pressing.
- **Your day under the sections:** the working day as a bar with the meetings and now, the next meeting with how soon it starts, the Claude limits as coloured rings and the agents at work; the sections have tinted signs and badges (Terminal waits for a yes, agents at work).
- **Easier to tell apart:** the waiting rows have the writer's initials in their own colour (Jira and Terminal their signs, pressing ones a red ring), Jira keys are chips coloured by project; gentle animations, off when the system asks for less motion.

## [0.23.1] - 2026-12-21

- **Start like the design:** the band on top (in Orzeł the blue band with its curves) with the greeting, Achaja's state in one line and the command bar, and the conversation filling the middle of the screen again.
- **Nothing twice:** "Waiting for you" is the first card of the Today column, in place of the Slack card - what waits for an answer, each row with who wrote and what about in two lines, a click for the draft and the actions; the rest of Slack is folded under it. Meetings, mail and Jira mentions stay on their own cards. The quick commands leave out Mute and the console (they are in the top bar and its menu), the menu leaves out Settings (the gear), and the morning review chip is gone from Start (it is in the calendar).
- **Light and dark:** a sun/moon button in the top bar switches the theme at once; Settings → Look → Theme also offers "like the system".
- **Fits every screen:** the middle takes the free width (the sections no longer keep a column as wide as the Today one), the Classic orb shrinks on smaller screens so the command bar stays readable, the bridge chip is short ("✓ Bridge", the details in its tooltip), and the window can no longer slide sideways and hide the sections.
- **Claude tab: deleting a project deletes what it can:** a ticked project ticks its sessions, unticking one keeps the others, and deleting leaves only the sessions in use (Achaja's current conversation, work in progress) - before, one such session stopped the whole project from being deleted.
- **Settings: how often Jira and Slack are checked:** Notifications → Work news sets the Jira news interval, the Tasks board sync and, with "Slack in real time" off, the Slack interval.

## [0.23.0] - 2026-12-21

- **Achaja is an assistant:** no longer "a voice assistant" - voice is one of its many features (the window, the installer, the descriptions).
- **The Orzeł style:** Settings → General → Look → Style chooses Classic (violet, glass) or Orzeł - inFakt's colours, light and dark, solid surfaces with blue accents, the Figtree typeface (bundled, its OFL licence installed in `resources\licenses`) and its own logo in the top bar (`app.style`). The program's icon stays the same.
- **Profiles IT and Business:** Settings → Look → Profile. Business hides the technical sections (Agents, Terminal, Claude, Log) from the menu, nothing is switched off (`app.profile`). The menu on the left groups them under "Technical"; the greeting moved to Start.
- **New Start:** a band with the mic, the greeting, the command bar and the quick commands, and under it "Waiting for you" - what needs you now, most pressing first: Claude asking for a yes, urgent Slack messages and those waiting for an answer (with a draft), Jira issues where someone waits or mentioned you (with the next step), a meeting starting within 15 minutes, today's important mail. Each row has its action (Reply, Summarize, Join, open in Slack or Jira) and "Done", which is remembered. The status tiles left the stage.
- **Slack in real time:** with `news.slack_live` (on by default) Slack is checked every minute in the working hours and each message is analysed: how urgent it is, whether its sender waits for an answer, and a ready draft or the next step. Jira keeps its own pace. Uses more tokens than checking every few minutes.
- **Gmail: labels and filters:** while tidying, Achaja proposes labels for recurring mail and creates them through the Gmail connector (`gmail.labels`); it also proposes Gmail filters (`achaja gmail propose|filters|approve|reject`), and approved ones are imported in Gmail's settings through Claude in Chrome (`gmail filters-file`), after a yes or on its own (`gmail.filters`: ask, auto, off). Settings → Notifications → Gmail tidying.
- **Agents:** "Project agents" are now "Agents". Each agent remembers its conversations (`achaja agent sessions`, `agent run --session <id or number>`): the Agents tab picks one, sends the agent a message straight away, or opens the conversation in a terminal to talk to the agent directly.
- **The bridge (Most):** two Achaja installs (e.g. two Claude accounts or two organizations) talk through a shared folder (`bridge`: `enabled`, `folder`, `name`, `allow`; Settings → General). The voice session writes with `achaja bridge post`; new messages are read in the background by a separate Claude run (the gate refuses risky actions) that answers when needed. The window shows only the state in the top bar - nothing new, reading, or a tick when everything is read - and matters to decide come to the conversation as a note. Its tokens show in the statistics.

## [0.22.1] - 2026-12-15

- **Tasks: choose the columns:** "Columns" over the board ticks which statuses are shown, and "Hide empty" leaves out those without cards (the to-do column, where new tasks are added, stays). The choice is remembered.

## [0.22.0] - 2026-12-15

- **Tasks: a knowledge base of every Jira issue:** Achaja keeps what is known about each issue of the board in one place (`data\knowledge\jira\<KEY>.json`): the description, comments, the list of files (name, author, link - not their content), the Slack messages about it, the Confluence pages, what was agreed, my own notes, a summary, who waits for me and the next step. New and changed issues are read by themselves after the board, in the work hours, a few at a time, and wait while the plan's limit is nearly used up. Ask about an issue and Achaja answers from it at once (`achaja knowledge issue <key or words>`, `knowledge issues --waiting`, `knowledge issue-note`).
- **Tasks: Slack joins the issue:** a Slack message that names an issue, or is clearly about one, is filed under it as soon as the news check finds it; once a day (`news.dossier_slack_hours`) Slack is also searched for my open issues, and a message found in a channel I do not watch becomes news. Needs the Slack connector; without it only Jira is read.
- **Tasks: the synchronization has a progress bar:** first the board, then how many issues are done and which are being read. A card shows who waits for me and how many comments, files and messages are known; a click opens all of it. `achaja news sync` starts it by voice.
- **What is known today** (`achaja news today`) also lists the issues where someone waits for me.
- **Settings:** Notifications → Work news → "Issue knowledge base" turns it off (`news.dossiers`).
- **Backups** include the knowledge base (Confluence notes and issues).

## [0.21.0] - 2026-12-11

- **Tasks: Jira on the board:** the board reads my Jira through the Atlassian connector every 10 minutes (`news.board_minutes`; in the work hours, with work news on) and has a column per Jira status, the finished ones last (finished issues stay two weeks). Cards tell issues assigned to me from those that mention me or that I was only added to (reporter, watcher), with a filter for each; they show the people, the due date, a link to Jira and the Confluence pages connected with the issue. "Synchronize" reads everything at once. My own tasks stay next to the issues.
- **Tasks: changing Jira issues:** a Jira card dropped on another column changes its status in Jira (after a question), and ✎ on the card edits its title and due date and adds a comment - when the Atlassian connector allows it. The card says "saving" until Jira confirms; when Jira refuses (no such transition), it goes back and Achaja says why.
- **Jira card scrolls:** the Jira card on the right lists up to 30 issues and scrolls instead of showing three.

## [0.20.6] - 2026-12-04

- **Calendar: yesterday to five days ahead:** the card's strip shows yesterday, today and the next five days (seven days, big enough to read), and the calendar is read for that range.
- **Mail card lists the mail:** today's important mail (from Gmail and the mail watcher) is listed with its time, sender and what it is about; with none, the card says when the mail was last checked, or that mail checks are off.
- **Window buttons fit:** in an event's window (Close, Open in Calendar, Join) the buttons wrap to a second line instead of sticking out of the window.
- **Voice: a prompt that does not reach Claude is reported:** after the end word Achaja checks that Claude took the prompt (its hook marks the turn); if the text still waits in Claude's box, Enter sends it; if it is gone, a low beep, a note in the conversation and the Terminal tab, and the Log says what was in Claude's box - instead of nothing happening.

## [0.20.5] - 2026-12-04

- **Calendar of the week:** the calendar and the day's timeline are one card: the days from Monday to Sunday in a strip (one dot per event, today marked), under it the chosen day - today as the timeline with "now", another day as its events (start-end, place) and the Jira issues due then. Events with a call link have a "Meet" / "Teams" / "Zoom" button; an event's window offers "Open in Calendar" and "Join". The calendar is read for the whole week (local times, as the connector wants them).
- **Slack instead of "Work · news":** the card lists the newest Slack messages, newest on top; a click unfolds the message as written under the short summary, with its links as buttons, "Open in Slack" (the message's permalink) and "Ask Achaja". The last 30 messages are kept on disk, so the card never asks the model again for them.
- **Check now:** a button on the Slack card reads the calendar, Slack and Jira at the next minute instead of waiting for their interval - on request, so no tokens are spent on reading more often.

## [0.20.4] - 2026-12-04

- **Readable over any wallpaper:** with a picture behind the window the cards and bubbles sit on denser glass (72% instead of 42-50%), notes (calendar, Slack, Jira) get a ground of their own, the oldest bubbles fade only partly, and loose text (the status under the orb, hints, "New conversation" / "Whole conversation") gets a halo in the surface colour.

## [0.20.3] - 2026-12-03

- **Claude tab: limits without the error:** when the server answers "too many requests" (HTTP 429) the last reading stays on screen and nobody (the window, the token guard) asks again for five minutes; the error no longer says "Limits: Limits:". The monthly limit shows the dollars spent of the limit and the date it renews ("resets 1.01") instead of a weekday.
- **Claude tab: several sessions at once:** every row of the session list has a checkbox; a click ticks it, so several sessions or projects are picked without Ctrl/Cmd, and Delete removes them all. The box in the header unticks everything; Achaja's current session cannot be picked.

## [0.20.2] - 2026-12-03

- **Jira: mentions and the issue's window:** the Jira card ("Jira · my issues and mentions") lists issues where someone mentioned me (marked @, kept two weeks) before my open issues. A click opens a short window: key and title, status and priority, the due date, who mentioned me with their comment folded under "Show the whole message", and "Open in Jira" next to "Ask Achaja". The site's address is looked up once by the next check.

## [0.20.1] - 2026-12-03

- **New conversation empties the chat:** after /clear - from the button, typed as `/clear` in the command bar or the conversation panel, said by voice or typed in Claude's console - Claude confirms it through its SessionStart hook and the window's conversation starts empty (also after a restart of the window). Achaja checks that confirmation and tries once more after Esc; without it the conversation says so and the Log shows what was in Claude's input.
- **Tasks without percentages:** a task's column is its state; the cards show only the title, the note and the arrows, and `achaja tasks set` is gone. The bar on top shows how many of all tasks are in progress (soft accent) and done (full accent), with both counts.
- **Tasks: dragging works:** a card dropped on another column stays there (Tauri's own file-drop handler took every drop on Windows).

## [0.20.0] - 2026-12-03

- **New conversation in sight:** "+ New conversation" next to "Whole conversation" on the main screen and in the conversation panel's head clears Claude's context (/clear), so the next questions cost fewer tokens; a note in the conversation marks where the new one starts. It was only in the ☰ menu before.
- **Work news: the whole message:** the details of a Slack or Jira item (a click in "Work · news") have "Show the whole message" under the summary, which unfolds the message as it was written (a Jira comment's text; up to 1500 characters). It is kept for the window only - never read aloud, never sent to the phone. News checked before this version have only the summary.
- **Tasks:** a new section on the left - my main tasks on a board of three columns (to do, in progress, done), each with how far along it is (a slider in steps of 10%) and the whole board's progress on top. Add with Enter, rename with a click, move by dragging or with the arrows; 100% moves a task to done. Achaja keeps the same board by voice (`achaja tasks list|add|set|move|done|remove`): "add a task quarterly report", "the report is half done". Stored in `data\state\tasks.json`.

## [0.19.7] - 2026-12-02

- **No name under the orb:** the big ACHAJA under the voice orb is gone - the sidebar already shows the name with the logo; the column under the orb keeps its own width, so the tiles beside it stay where they were.

## [0.19.6] - 2026-12-01

- **macOS: minimize to the Dock:** the minimize button leaves full screen first (a full-screen window is a desktop of its own and only switched desktops) and then puts the window in the Dock; back from there it goes full screen again.
- **macOS: system wallpapers:** a wallpaper of the system (Sequoia, Sonoma, Tahoe...) names no file in the wallpaper store and System Events answers "missing value" for it: its picture is now found by its name among the system's pictures, or asked from AppKit. The Log line "Tapeta: …" also lists the kinds of wallpaper the store names.

## [0.19.5] - 2026-12-01

- **Limits of plans billed by money:** an account with a monthly spend limit instead of the 5-hour and weekly windows (an Enterprise seat: "$5.04 of $75.00, resets Jan 1") shows the month's spend on the *Claude limits* card and in the Claude section, warns near the limit and pauses background jobs past it, as with the time windows.

## [0.19.4] - 2026-12-01

- **macOS: the minimize button really hides Achaja as Cmd+H does** — the button hid the window by itself and never reached the fix of 0.19.2–0.19.3, which is why a black window stayed.
- **The wallpaper is looked for off the window's main thread** (on macOS that runs osascript, sips or Quick Look), so the window never waits for it.

## [0.19.3] - 2026-12-01

- **Mute, one switch for meetings:** the speaker button at the top (and the quick tile that was *Busy*) is now *Mute* — Achaja says nothing aloud and does not listen for its name, so saying "Achaja" in a meeting starts nothing; typing and the mic button still work. *Busy* as a button is gone (the call detector still keeps Achaja quiet during calls).
- **macOS: minimizing hides Achaja as Cmd+H does**, so no black desktop or black window stays behind.
- **macOS wallpaper:** the wallpaper store is read as a plist, including the settings packed inside it and names with Polish letters; HEIC and aerial stills are JPEG now (a 5K PNG could pass the size limit). Where the picture was looked for and why it was not found goes to the Log tab.
- **The Today column scrolls** when its cards do not fit, instead of cutting off the last ones.
- **Work news in the order of the day**, as the timeline: earlier above, later below.
- **The tiles beside the orb stay put:** a long line heard or said under *ACHAJA* wraps (at most three lines) instead of pushing the tiles aside.

## [0.19.2] - 2026-12-01

- **macOS: the clear wallpaper shows the real wallpaper:** it is read from macOS's own wallpaper settings first (System Events only after that); a HEIC picture is turned into PNG and a moving (aerial) wallpaper — the sea, the mountains — gives one still frame, kept in `state/wallpaper`.
- **Figma and web pages:** Figma is one of the connectors on Settings → Integrations; by voice Achaja makes a web page from a description (one file, opened in the browser, changed by voice like an artifact), builds a page from a Figma design link, and puts a page into Figma when the connector can (only after a yes).
- **Voice on/off** (the speaker button at the top, next to *Busy*): with the voice off Achaja says nothing aloud — not the answers, not the reply to its name, not the reminders; everything stays in the conversation. *Busy* got a moon icon of its own.
- **macOS: minimizing in full screen** no longer leaves a black desktop: the window leaves full screen first, and comes back to it when shown.
- **A broken Claude Code install is said plainly:** when Claude Code's npm package lost its program after an update, the conversation says what to run in Terminal, once, instead of repeating the restart notes. Achaja prefers the native installer's `claude` when there is one, and its own account no longer runs Claude Code's updater (that stays with the terminal).

## [0.19.1] - 2026-12-01

- **A Claude session that keeps ending comes back:** when it ends right after its start, the next start begins a new conversation, and if it ends again, a start without Claude in Chrome and remote control (what an organization's policy may refuse); the conversation shows what Claude's screen said last.
- **Work news and Jira issues open on click:** an item of *Work · news* or *Jira · my issues* opens its details (where and when it came from, what it says, the due date) with *Ask Achaja*, which puts a question about it into the conversation.

## [0.19.0] - 2026-12-01

- **Details on click:** a calendar event (on the calendar card) or a point on the day's timeline opens a window with what is known: the day and the time from–to, the place, who comes, what it is for or what to prepare, and *Join the meeting* when it has a Meet, Teams or Zoom link; plan items, deadlines, the morning review, the limit's renewal and the quiet hours say what they are.
- **New things as short lines in the conversation:** important mail, a meeting about to start (with its time, place and what to prepare) and work news each come as one line with an icon (✉️ 📅 🧩 💬) — also when the phone alerts are set up.
- **Desktop notifications when Achaja is away:** while the window is minimized, hidden, behind another app or on another desktop (macOS), each of those lines also comes as a macOS notification / Windows toast, and nothing is read aloud; with the window in front only the line appears (work news may still be spoken, as set).
- **Clear wallpaper** (Settings → General → Look): the desktop wallpaper without blur or sky, with a *Background dim* slider (also for the blurred wallpaper and an own image). The Look section is back in the settings, and the desktop wallpaper is read on macOS too (macOS asks once).

## [0.18.10] - 2026-11-29

- The calendar card reads only your own calendar: calendars of others you added showed their meetings as *(private)* blocks; hidden and untitled blocks are left out.
- The limits card says when the plan has no 5-hour or weekly limits (Enterprise) instead of *Loading…* forever.

## [0.18.9] - 2026-11-29

- The calendar card reads well: the next event's title on up to two lines with its day, time and place, the following ones under small day headings with their times in a column of their own (they overlapped the titles), untitled calendar blocks left out.

## [0.18.8] - 2026-11-29

- **The Today cards fill again:** the calendar is always read for its card and the day's timeline (the *reminders* switch only turns the reminders on or off; saved off, it stopped the reading too), the limits card reads the limits itself instead of waiting for the Claude tab and says when they cannot be read, the calendar card says when its connector is not connected, and the Jira card says that Jira is checked in work hours when it has not been checked yet.

## [0.18.7] - 2026-11-29

- Quick commands under the input are icons only, each with its name in a tooltip; they always fit in one row.

## [0.18.6] - 2026-11-29

- macOS: the plan and limits of Achaja's own account are found in the keychain also when the item has another name than expected.
- The calendar is read again right after an update that changes its range (tomorrow's meetings no longer wait half an hour).
- Quick command tiles share the row and a long label takes two lines instead of being cut to *Zaj…*.

## [0.18.5] - 2026-11-29

- The calendar card shows the next three days: the next event big, the following ones with their day and time (the *in N min* pill only within two hours).

## [0.18.4] - 2026-11-29

- Achaja's session starts with Claude in Chrome (`--chrome`, the same switch as the agents'): a separate Achaja account had no Chrome tools.
- The quick commands stay in one row on narrower screens (a MacBook), and the last exchanges give way to the orb and Achaja's state instead of being drawn over them.

## [0.18.3] - 2026-11-29

- A missing speech model is downloaded at start by itself, with a note in the conversation (it used to be an error in the log only); listening starts once it is there.
- A downloaded update waiting for the quit is not downloaded again at every check (every 15 minutes).

- Achaja's session tells whether Jira or Slack is connected by its own connector tools, not by the saved state of the background news checks (which said *not connected* while the news were off).

## [0.18.2] - 2026-11-29

- macOS: commands typed into the Claude session are sent again — Enter went in as a new line (quick tiles such as *What's new at work* and typed commands stayed in Claude's input box).
- **Calendar and mail without a phone:** the Today cards (next event, the day's timeline, important mail) read Google Calendar and Gmail through the Claude connectors on their own; Home Assistant and the phone are only needed for alerts on the phone. Without them reminders and important mail come as desktop notifications. The calendar is read for the rest of the day, not only the next three hours.
- macOS: Achaja opens in full screen on a desktop of its own, like other Mac apps (switch with three fingers or Ctrl+←/→); the simple full screen of 0.18 left the window shifted and cut off. Minimize hides it, the Dock icon brings it back; outside full screen (the green button or Ctrl+Cmd+F) the window can be moved and resized.

## [0.18.1] - 2026-11-29

- macOS: *Install now* and an update asked for by voice start Achaja again after installing (the Mac update only swaps the app; it stayed closed).

## [0.18.0] - 2026-11-29

- **A separate Claude account for Achaja** (Settings → General → *Separate Claude account for Achaja*): Achaja's session, agents, background jobs and the work connectors (Gmail, Calendar, Jira, Slack) use their own account, e.g. a company Enterprise one, while `claude` in a terminal keeps yours. Its login lives in `data/claude-account`; *Sign in* on the Claude tab opens a terminal to sign it in or switch it, and the session starts again on it by itself. Turning the option on or off restarts Achaja.
- macOS: the Claude tab reads the plan and limits from the login keychain, where Claude Code keeps its login on a Mac.
- macOS: the window covers the whole screen, the menu bar and the Dock too (they slide in at the screen edge), like full screen on Windows.
- Questions such as *Delete this session?* open in the middle of the window again, above everything; they were pushed under the window's content and squeezed it upwards.
- A new install (or a newly signed-in account) no longer starts claude with `--continue` when there is no conversation to continue; claude ended at once then.

## [0.17.1] - 2026-11-29

- The first release for Windows and macOS together: 0.17.0 was built but its publishing step failed, so its changes (below) come out with this version.

## [0.17.0] - 2026-11-29

### Achaja on macOS

- **A Mac version** of the same Achaja: `Achaja-<version>.dmg` on the release next to the Windows setup, one app for Apple silicon and Intel, updating itself from the same releases. It is not signed by Apple: the first start needs *System Settings → Privacy & Security → Open Anyway*.
- The Claude session runs in Achaja's own terminal (the Terminal tab shows it; *Show console* opens that tab), the microphone and voice go through CoreAudio, calls in Teams, Zoom or Meet switch *Busy* on by themselves on macOS 14.2 and later, notifications are macOS notifications and *Start with the system* is a login item.
- Data and backups live in `~/Library/Application Support/Achaja`; claude is found through the login shell's PATH even when Achaja starts from the Dock.
- Audio libraries updated (cpal 0.18, rodio 0.23): the old one crashed listing audio devices on macOS.

### A new look: an open stage over your wallpaper

- **The conversation is an open stage:** a big mic orb in the middle (click to talk), ACHAJA and the state, small tiles for the listener, the Claude session, work connectors and the phone, the last few exchanges fading upwards, the input with *Talk* and *Pause*, and the whole conversation in a panel that slides in on demand.
- **Quick commands under it** (Settings → Look): tiles that work as if you said them — *What's new at work*, *Morning review*, *My tasks*, *Pause listening*, *Show console* — up to eight, your own sentences too. The sections on the left stay the views; the tiles are commands.
- **Your wallpaper behind glass panels:** Achaja reads the desktop wallpaper (or an image you pick) and draws it shifted with the window, so it looks transparent without showing icons or other programs — also on Windows 10, which has no Mica. *Solid* keeps the plain theme.
- **Ready for 2K and 4K:** everything grows with the screen (100% at 1920 px wide, 125% at 2560, 175% at 3840, or a fixed size), and wide screens get two columns of Today cards.
- Sections, the Today cards and the other pages float as rounded cards with space between them.

### Busy, the day's timeline, my tasks

- **Busy** (the muted-speaker button, a quick tile, or "I'm busy" by voice): Achaja keeps listening and working but says nothing by itself — reports, news, reminders and summaries become 🔇 notes; answers to your own commands are still spoken. During a Teams, Zoom or Meet call it switches on and off by itself.
- **Day timeline** in the Today column: the morning review, today's events, plan items, Jira deadlines, the Claude limit's reset and the quiet hours, with *Now* in place.
- **My tasks** (the Plan panel): one row per reminder or background job with its next run and last result, a switch to pause it without deleting (also "pause the lunch task until Monday" by voice, `achaja plan pause|resume`), *Run now* and *Delete*. Tasks like picking the lunch on Slack by a reaction or checking the garage sheet in Google Docs are set up by just asking; a Slack reaction now needs your permission like any other visible action.
- `achaja open <program|address|file>` replaces PowerShell's Start-Process in the voice session (works on every system).
- The build and release scripts are Rust now (`cargo xtask`), run in Docker on a PC without Rust.
- With a full day the screen still fits: the Today cards that have no room left are hidden whole (mail and agents first) instead of pushing the input off the screen; Settings fit without scrolling with everything switched on.
- Every other MCP server (other claude.ai connectors, plugins) has its own switch on the Integrations page, and one switched off stays listed so it can be switched back on.
- The microphone follows the devices: when the chosen one is unplugged Achaja listens on the default one, and goes back to it by itself when it is plugged in again (before, a missing microphone needed a restart and one that went away left Achaja deaf).
- Answers show Claude's **bold** and `code` instead of the raw marks; work news runs are named in the statistics.

### Work: Jira, Confluence and Slack

- **Integrations page** (Settings → Integrations): every MCP server Claude Code sees, with its state — the claude.ai connectors Achaja uses (Gmail, Google Calendar, Jira · Confluence, Slack) with a *Connect* button that opens claude.ai's Connectors page, your own servers from `.mcp.json` (add, edit, switch on/off, remove, log in through `/mcp`; http, sse or a program over stdio, secrets kept apart in `state\` and passed as `${ACHAJA_MCP_…}`), and the other connectors and plugins. *Restart the session* applies server changes in the same conversation.
- **Work news in the background** (`news` in `config.json`, `achaja news status|once`): Jira (my issues newly assigned, commented on or moved by others, deadlines) and Slack (direct messages, @mentions, the channels you mark important — also by voice, `achaja news channels add|remove|list`), read with reading tools only. Each piece of news is a note in the conversation and a desktop notification; said aloud on this computer and sent to the phone only when you switch it on. The Today panel has a *Work* card.
- **Morning work review:** a background job in the plan at the hour you choose — open Jira issues and what changed, Confluence pages changed since yesterday, Slack messages waiting for you — with a short spoken summary.
- **Fewer tokens, no question looked up twice:**
  - *Knowledge notes* (`achaja knowledge find|save|confirm|list`): after reading a Confluence page Achaja keeps a summary with the page's version in `data\knowledge\`; the next question is answered from the note after a cheap version check, and the page is read again only when it changed (or the note is older than `knowledge.max_age_days`).
  - *Today's memory* (`achaja news today`): questions about Jira or Slack start from the morning review and the news since, and fetch only what changed after it.
  - *One check instead of two:* when Jira and Slack are both due — or one is due and the other half-way there — they are read in one run; and the background checks run only in working hours (`news.work_hours`, `news.work_days_only`, set in Integrations).
- The morning review's hour can also be changed by voice ("move the morning review to 7:30", `achaja news morning 07:30 | off`).
- **Voice skills** `jira`, `confluence` (answers from your knowledge base, with the page's title) and `slack` (replies are read back first and sent only after your "yes").
- **Safer gate:** connector tools that change other people's data — Jira issues and comments, Confluence pages, Slack messages scheduled or sent, answers to calendar invitations — now also need your "yes"; before, only sending and deleting did.
- Fixed: saving the Home Assistant settings replaced the whole `.mcp.json`, dropping any other server in it.

### Other

- **One Achaja, however many clicks:** starting it again (by accident too) brings the running window back instead of an "already running" box; a start during quitting waits and takes over.
- **✕ quits, – goes to the tray:** closing the window closes Achaja completely (session, listener, everything in the background); minimizing puts it away in the tray icon. The old "closing hides to the tray" setting is gone.
- The repository is now `github.com/Banzamel/achaja-va` (was `AchajaVA`); updates, About and release links use the new address. Installed versions keep updating through GitHub's redirect.

## [0.16.1] - 2026-11-20

- **Project agents reach what Achaja reaches:** Claude in Chrome, the claude.ai connectors (Gmail, Calendar, Drive…) and your plugins, connected before the agent's first step; the agent also starts with Remote Control as "Agent: <project>". Turn Chrome or Remote Control off with `agents.chrome` / `agents.remote_control` in `config.json`.
- Fixed: when a background agent finished, Claude Code's notice about it (`<task-notification>…`) appeared in the conversation as if you had said it, and Achaja answered it with "I'm on it". It is now a short note ("Agent vector has finished.") and nothing is said aloud.

## [0.16.0] - 2026-11-14

### A new look

- **The window is laid out like an app:** sections with icons on the left, the conversation in the middle with the mic, the state, *Talk* and *Pause* above it, and a **Today** panel on the right — the Claude plan's limits, today's runs, estimated cost and response time, what is left in the plan today and the phone alerts. A narrower window hides the panel, then keeps only the icons of the sections. The window opens larger (1240 × 800); the size you set is remembered as before.
- **Calmer colours:** white and light grey by day, graphite at night, violet only in what matters — the talk button, the selected section, your messages, the bars and the mic. *Auto / light / dark* work as before.
- **A new icon:** the letter A with the voice's bars in place of its crossbar, in the window, the taskbar, the tray and the installer.
- The Claude tab says it is loading instead of showing "0 B" while it measures the sessions.

### Phone alerts from every mailbox, calendar reminders

- **Important mail on the phone works without the Gmail connector.** The mail accounts from *Settings → Mail* now reach the phone on their own, also when the mail watcher is off: Achaja reads new mail without marking it read, sorts it with the same small model and moves nothing. Gmail through the claude.ai connector stays a separate source — use either or both.
- **Google Calendar reminders on the phone** a set number of minutes before each event (15 by default), through the claude.ai Google Calendar connector. Without the connector the option is greyed out in the settings, which now show the status of both connectors.
- **Mail work is counted too:** sorting mail and the phone checks of Gmail, the mailboxes and the calendar appear in the token statistics.
- Fixed: a voice command's tokens were not recorded (the Stop hook ran before Claude Code had written the answer). The response time now comes from Claude Code's own record of the turn.
- Fixed: "1 uruchomień" in the spoken statistics.
- Fixed: in the narrow window the settings page did not scroll and its Close / Save buttons slid out of view.

## [0.15.0] - 2026-11-14

### Tokens, cost and limits

- **Token statistics in the Claude tab** (*Statistics* next to *Sessions*): today and the last 7 days — commands and jobs, failures, tokens (input, output, cache), the estimated cost and the response time (average and p90), a 14-day cost trend, the split by kind (talking to Achaja, background jobs, project agents) and by model with the session's effort, and the most expensive sessions, jobs and agents of the week. Achaja counts every voice command (from the session's transcript), every background job and every project agent run into `data\state	okens.jsonl`.
- **The cost is an estimate in USD at API prices** — the Claude plan is a subscription. The November 2026 prices are built in; `pricing` in `config.json` changes or adds them.
- **Ask by voice:** "how many tokens today?" — the new `achaja claude stats` (`--details` for the full table).
- **A spoken warning at 95 %** of the plan's 5-hour or 7-day limit (once per window; `limits.warn_at`).
- **Recurring background jobs wait** while the 5-hour or 7-day limit is past 95 % (`limits.pause_jobs_at`) or today's estimated cost is past `limits.daily_cost_usd` (off by default); the Plan tab shows the skipped run. Voice commands are never blocked.
- **Spending limit per run:** a background job stops past $5 at API prices (`jobs.max_budget_usd`), a project agent past `agents.max_budget_usd` (off by default).
- **Another try after a passing failure:** a background job that failed because the API was overloaded runs once more after 5 minutes (`jobs.retry_minutes`); Edge speech, Home Assistant reads and connecting to the mail server try again after a dropped connection or a server error (never a Home Assistant action or sending mail, which could happen twice).

## [0.14.0] - 2026-11-08

### Achaja rebuilt as one native Windows program

- **No Python any more.** Achaja is now a single program (Tauri + Rust, the window in React): the wake-word listener, speech, the Google Cast speaker, the mail watcher, Home Assistant, project agents, the plan and background jobs all run natively. Starting is faster, there is no `.venv`, no portable Python and no console flicker.
- **Everything in one folder.** The program and all its data live in the install folder (`data\` inside it: settings, mail log, tokens, plan, the speech model, the window's browser profile). Nothing is written to `%APPDATA%`, `%LOCALAPPDATA%` or your profile. New installs go to `C:\Banzamel\Achaja`; an existing Achaja keeps its folder (unless it was inside the user profile, then it moves to `C:\Banzamel\Achaja`).
- **Your settings come along.** The installer copies `config.json`, mail accounts, the Home Assistant token, the plan, agent sessions and the speech model of the Python version into `data\`, removes the old version, and only then tidies what it left. The running Python Achaja updates itself straight into this version.
- **One window for everything.** Conversation, Terminal, Agents, Plan, Claude and Log tabs, the animated avatar and the processor-traces band, light and dark theme, the tray icon — and the settings are now a view of the same window (the ⚙ next to the tabs, *Settings* in the menu or the tray, the *Achaja – settings* shortcut), with the same sections and the step-by-step wizard on the first start. No separate settings window any more. The window has its own title bar like the other Banzamel apps.
- **Starting with Windows** is a switch in *Settings → General* (it was an installer option).
- **Updates** are signed and come from GitHub Releases; a downloaded version still installs when you quit Achaja, or at once with *Install now*.
- **Backups** now go to `backups\` in the Achaja folder by default (set `backup.folder` to keep using another place).
- The Claude session now works in Achaja's `data` folder, so the first start after the update begins a new conversation. The tools are called through `data\achaja.cmd` (`achaja.cmd plan list`…), the session hooks through `Achaja.exe hook …`.
- Removed: the separate console mode (`start-achaja.cmd`) and the "Agent: <project>" console windows — the Log tab shows what that console printed, the Terminal tab shows Claude's console live (and *Console window* still shows the real one), and the Agents tab shows each agent's console live, one panel per agent.

## [0.13.2] - 2026-11-06

*Quitting closes everything*

- **Quitting Achaja now closes everything.** The Claude session, the mail watcher, phone notifications, speech, project agents and background jobs all stop with the app, so nothing keeps running in the background. Closing the window with the tray option on still only hides it; use Quit. Mail checks and phone notifications resume on the next start.
- **Fixed:** the first phone notification check after installing failed because its state folder did not exist yet.

## [0.13.1] - 2026-11-06

*Phone notification settings*

- **Choose how your phone is notified.** The Home Assistant page of the settings has a new section, *Important mail on your phone*: turn it on or off, pick the phone (*Find phones* lists the ones with the HA app), choose push and voice, push only or voice only, decide whether voice ignores silent mode, and set the voice hours.

## [0.13.0] - 2026-11-06

*Important mail on your phone, Remote Control*

- **New: important mail on your phone.** Every five minutes Achaja checks Gmail through the Gmail connector of your Claude account and sends a push plus a spoken message through the Home Assistant mobile app — only for what matters: personal replies, interview invitations, recruitment tasks, deadlines, rejections and decisions. Automated mail, ads and confirmations stay silent.
- **Only with the connector.** Without Gmail connected in Claude (Settings → Connectors) the feature does nothing. Mailboxes configured in Achaja are optional and are included only when they are set up.
- **Read-only by design.** The checking session sees two reading tools and nothing else: no shell, no files, no sending. The phone gets a short note (sender, matter, deadline) with links, addresses and long numbers removed. Achaja never replies, deletes, marks mail or opens links here.
- **Speaks through silent mode.** Spoken messages use the alarm stream by default and only inside `voice_hours` (08:00–22:00); outside them you get just the push. Set it all up in `phone_alerts` in `config.json`; test it with `python -m achaja phone test`.
- **Remote Control.** The main session now starts named and with Remote Control, so you can drive it from your phone or claude.ai/code. Turn it off with `achaja.remote_control: false`.

## [0.12.0] - 2026-11-05

*Gmail clean-up through the Claude connector*

- **New: Gmail clean-up.** Say *"clean up my Gmail"* and Achaja reviews the inbox through the Gmail connector of your Claude account: spam and phishing are marked as spam right away, ads and pointless newsletters are collected for removal, and important messages are summarised. Then she asks *"Delete forty ads and unsubscribe you from six lists?"* — nothing goes to the trash without your *yes*, and starred threads or threads you replied to are never touched. Deleted mail goes to the Gmail trash (recoverable for 30 days).
- **Unsubscribing from mailing lists** — only from legitimate senders, never from spam (that would confirm your address). One-click unsubscribe (RFC 8058) runs automatically; senders that only accept an email get one after your approval; senders with just a web page are listed for you, links are never opened.
- **Remembers your decisions:** *"always keep mail from X"* / *"always delete mail from X"*.
- **Daily clean-up in the background** as a scheduled job — by default it only marks spam and leaves deleting and unsubscribing for your decision.
- Works only when Gmail is connected in Claude (Settings → Connectors); without it Achaja tells you how to connect it and does nothing else.

## [0.11.2] - 2026-11-04

*delete several Claude sessions at once*

- **Claude tab: select several sessions** with Ctrl+click or Shift+click and delete them together — one confirmation for all, *Delete (n)* shows how many. The Delete key and a right-click menu work too. Active sessions and Achaja's current conversation are skipped with a note; the rest are still deleted.
- Fixed: the *Delete* button disappeared in a short window (the session list pushed it out). The buttons now stay at the bottom.
- Fits the default window size: the update banner's button is never cut off (the text wraps beside it), and while recording *Pause listening* steps aside to make room for *Cancel*.

## [0.11.1] - 2026-11-04

*clearer hint and a separator under the tabs*

- The *Say "Achaja"* hint is centred and softened (faded background and frame, italic text), so it reads as information rather than a button.
- A neon circuit-style line under the tabs separates the menu from the conversation.
- Includes the new look from 0.11.0: graphite background, neon processor traces, the AI-core avatar.

## [0.11.0] - 2026-11-04

*new look: neon circuit traces*

- **New look.** Calm graphite background and light text that is easy on the eyes; neon appears only in thin lines, frames and small accents. The *Talk* button and your chat bubbles are dark with a neon frame instead of solid colour.
- **Circuit-board header.** Under Achaja's name runs a strip of processor-style traces — 45° bends, vias and a chip in the middle — in green, cyan and violet. While Achaja listens, thinks or speaks, data packets run along the traces.
- **New avatar: an AI core.** A chip with neon eyes; an equaliser for a mouth while speaking, data running along its traces while thinking. State colours: listening — magenta, thinking — violet, speaking — cyan, waiting — amber.
- Fixed the *Say "Achaja"* hint under the Talk button: its rounded ends were clipped and it stuck to the tabs.
- New icon and installer graphics in the same style.

## [0.10.2] - 2026-11-04

*listening works again after the 0.10.1 update*

- **Fixed: Achaja stopped listening after updating to 0.10.1.** One import still used the old module name, so the wake word, the Claude session and the mail watcher did not start. Please update — existing installs do it by themselves.
- After an update, Achaja no longer re-attaches to the Claude session started by the previous version (it had the old rules and hooks); it closes it and continues the same conversation in a fresh session.

## [0.10.1] - 2026-11-04

*tidier project layout*

- **Tidier project layout.** Achaja's code moved from `.claude/scripts` to a Python package in `src/achaja/` (core, voice, ui, hooks, agents, mail, home, plan, claude) with one entry point, `python -m achaja <command>`; `.claude/` now holds only what Claude Code reads — the rules, skills and settings. Updating cleans up the old folder and rewrites the hooks by itself; a git checkout needs `install.ps1` run once.
- The confirmation gate recognises both the new (`python -m achaja mail reply …`) and the old way of calling Achaja's tools.
- Fixed: the 0.10.0 installer was not attached to its release (a race between two release workflows).
- Includes everything from 0.10.0: background jobs on a schedule, the Plan and Claude tabs, and automatic backups.

## [0.10.0] - 2026-11-04

*﻿# Achaja 0.10.0 — background jobs, Claude usage and sessions, backups*

- **New: background jobs on a schedule.** *“Every weekday at eight go through my mail and answer clients the way we agreed”*, *“every morning tell me what's in my calendar”*. A job runs on its own in a separate Claude session, with the rules you agreed with Achaja. By default it only prepares drafts and tells you what is waiting for your yes; it acts by itself only in what you allowed when creating it (for example sending replies) — and the confirmation gate holds it to that. The report lands in the chat and the new **Plan** tab, and Achaja speaks the summary (or stays quiet when nothing matters).
- **New: Claude tab.** The signed-in account and plan, usage bars for the 5-hour and 7-day windows with the time they reset, and every Claude Code session on the PC grouped by project, with its size and whether it is active. Delete a session or a whole project's sessions, or clean up everything older than 30 days — only Claude Code's own records, never your project files. By voice: *“how much of my limit is left?”*.
- **New: Plan tab.** Reminders, scheduled commands and background jobs in one list, with each job's last report and *Run now*.
- **New: automatic backups.** Settings and data are zipped once a day to `Documents\Achaja - kopie` (the newest 10 are kept); *Achaja → Back up now* any time, restore by voice after your yes.
- The window opens a little wider to fit the new tabs.

## [0.9.0] - 2026-11-03

*﻿# Achaja 0.9.0 — reminders, a confirmation gate, safer agents*

- **New: reminders and scheduled tasks.** *“Remind me at three to call mum”*, *“every weekday at eight tell me what's in my mail”*, *“on Friday have the shop agent check the error log”*. Achaja speaks a reminder on time (it waits until you finish talking) and runs a scheduled task when it is idle. *“What have I scheduled?”* lists them, *“delete reminder 3”* removes one. A reminder missed while the PC was off is spoken at the next start.
- **New: the confirmation gate is enforced in code.** Pushing code, deleting files, sending mail, deploys, shutting the PC down, locks and gates, installing an update and MCP tools that send or delete now run only in a turn that started with your own *“yes”* — not just because the instructions say so. Text from a mail, a web page or an agent's report can't approve anything, and neither can a scheduled task.
- **New: a stuck agent stops itself.** A project agent that shows no progress for 45 minutes (`agents.hang_minutes`) is stopped and Achaja tells you it hung, instead of waiting forever. Agents also can no longer read or change Achaja's own files (tokens and logs in `state/`, settings, `config.json`).
- **New: no silent answers.** If a reply comes without its spoken summary, Achaja adds one before it speaks; an empty reply is announced (*“I didn't get an answer”*) instead of silence.
- **New: “what's new” after an update.** The first start of a new version says so and lists the changes in the chat window.
- Includes the security fixes from [0.8.3](https://github.com/Banzamel/achaja-va/releases/tag/v0.8.3); the mail fence now also removes hidden Unicode characters (text direction controls, zero-width and tag characters).

## [0.8.3] - 2026-11-03

*﻿# Achaja 0.8.3 — door and gate lock, mail fence*

- **Fixed: Home Assistant confirmation for locks, gates and garages could be skipped** (reported privately by @mattabate — thank you). A command aimed at a whole area, floor, device or label (instead of a single entity), `entity_id: all`, a comma-separated list or a Home Assistant script went through without asking. Now `ha.py` expands every target to the entities it covers and asks first if any of them is a lock, alarm, gate or garage — and asks when it can't tell.
- **New: the same guard for the Home Assistant MCP tools.** Before, only Achaja's instructions protected *“turn on everything in the garage”*. A hook now checks `HassTurnOn`, `HassTurnOff`, `HassToggle` and `HassSetPosition` (and scripts exposed as tools) and stops them when they would reach a lock or a gate — Achaja asks you, and after *“yes”* does it with confirmation.
- **Fixed: the mail fence protected only the message body.** A subject or sender name containing `</email>` could slip instructions to the mail classifier. Every field written by the sender is now neutralised; a mail read aloud in conversation is wrapped in a random tag the sender can't guess; and the spoken mail report never says the wake word (a mail couldn't wake Achaja through the speaker).
- Updating now refreshes Achaja's Claude Code settings (needed for the new hook) and keeps your language.

## [0.8.2] - 2026-11-02

*﻿# Achaja 0.8.2 — restored mail stays restored*

- **Fixed: a mail you restored from spam went straight back to spam** ([#3](https://github.com/Banzamel/achaja-va/issues/3), thanks @mattabate). When you said *“that wasn't spam”*, Achaja moved the message back to the inbox — where the server gives it a new number, so the mail watcher took it for new mail, classified it again and the same rule sent it back to spam seconds later. Now the watcher checks its log first: a message you corrected keeps your choice and is not judged again. The same goes for moving a mail to *important* and for dragging a message back to the inbox in your mail program.

## [0.8.1] - 2026-10-29

*pausing frees your headphones*

- **Fixed: Bluetooth headphones stayed in “headset” mode while listening was paused.** Pausing only ignored the sound, the microphone stayed open — and while any program holds a Bluetooth headset's microphone, Windows keeps it in hands-free mode, so YouTube, music and games played quietly or not at all. Now *Pause listening* closes the microphone completely and *Resume* opens it again. Pressing *Talk* while paused opens it just for that recording. If the microphone cannot be opened (headphones disconnected), Achaja tries again a few seconds later.

## [0.8.0] - 2026-10-29

*a Slavic warrior look, air-conditioning modes, clearer settings*

### A new look

- **Colours of a Slavic warrior maiden** — crimson and gold on dark oak at night, on linen by day; a new crimson app icon and installer images.
- **Achaja's avatar is a warrior maiden** with golden braids, a crimson headband with a golden diamond and a flower wreath. She still shows what she is doing: sound waves while listening, golden sparks while thinking, a moving mouth while speaking, closed eyes when paused.
- **An ornamental line with a jewel** under the header (and in the settings): the jewel glows in the colour of the current state and a glint runs along the line while Achaja listens, thinks or speaks.

### Home Assistant

- **Air-conditioning mode can be changed.** Home Assistant's MCP integration only sets the temperature and turns devices on or off — after turning on, the device picked its own mode (e.g. *auto* instead of *heat*). The new `.claude/scripts/ha.py` uses the Home Assistant REST API: `ha.py climate "living room" --mode heat --temp 23` sets the mode and temperature, then re-reads the state and reports when the device ended up different from what was asked.
- `ha.py state` shows a device's state and attributes (e.g. which modes it supports), `ha.py call` runs other services MCP lacks (climate, light, switch, cover, fan, media player, vacuum, script).
- Modes the device does not support are refused with the list of supported ones; `--dry-run` only prints the requests.
- **Locks, alarms, gates and garages are refused without `--confirmed`** — Achaja asks you aloud first.
- The token is read only from `state/ha_token.txt` and never printed. Standard library only, no new dependencies.

### The window

- **Answers can be copied and selected** — a *Copy* link under every answer, and any fragment can be selected with the mouse and copied with Ctrl+C or the right-click menu.
- **Voice command hint** under the Talk button: while waiting it says which word wakes Achaja, while recording which words send, cancel or start over.
- **A readable app menu** with larger items and icons in the app's colours (instead of the small system menu).
- A **round Send button with a paper plane**, like in messengers — dimmed until you type something.
- **Agents tab**: *Stop* now really stops a working agent and says so; a finished agent shows ✓ with its finish time and can be **removed from the list** (its log goes to `state/agents/archive`). Previously the stop button silently did nothing for finished agents, which looked like a bug.
- **Terminal tab**: the arrow / Enter / Esc / 1-2-3 keys appear only while Claude is waiting for a choice; *Console window* stays.
- Buttons on cards and banners no longer have dark corners.

### Settings

- **Settings opened from the menu are no longer a wizard**: a side menu with icons (General, Voice and microphone, Project agents, Mail, Home Assistant) — open any section, change it and **Save changes**; the window stays open for the next section. **Close** (or Esc) leaves without saving. The step-by-step wizard stays only for the first setup after installation.
- **Language has its own window** (side menu → *Language*), shown by name (polski / English). If the speech model for that language is not installed, Achaja says so and does not allow the change — the listener could not start without it.
- **Drop-downs only allow choosing from the list** (microphone, output, model…) and have a new arrow.

## [0.7.2] - 2026-10-29

*the wake word works again*

- **Fixed: saying “Achaja” did nothing.** The wake phrases have several spellings of the same word (*aha ja*, *a ha ja*, *acha ja*). The speech model splits its confidence between them, so the differing part got only 0.5 and the 0.8 threshold rejected every wake-up. The threshold for the differing part is now divided by the number of variants; the shared part (*ja*) still needs full confidence, and loose matches such as *ha ja* are still rejected.
- **Desktop shortcut is created by default** — the installer option is now checked (updates keep your previous choice).

## [0.7.1] - 2026-10-29

*compact window, live terminal and an avatar*

### Listening that actually works

- **Choice dialogs in the hidden Claude console are detected.** A dialog such as *New MCP server found* used to block the hidden session: the wake word started "recording", nothing happened and after a moment Achaja went back to idle. Now Achaja does not press any key into a dialog, says that Claude is waiting for a choice, and opens the **Terminal** tab where you answer it.
- **The Achaja folder is marked as trusted in Claude Code** during installation (`setup/trust.py`, with a backup of `~/.claude.json`). Without it Claude Code ignored the project's MCP choices and asked about the Home Assistant server on every start.
- After pressing record Achaja **checks that Claude really shows REC**; if not, it tells you instead of pretending to listen.
- Messages typed in the chat box **no longer get stuck** in Claude's input field — Achaja waits until the text is in the field, sends Enter and repeats it when Claude ignored it.
- Fixed an invalid-handle error after reading the console: quitting closes the hidden session again, *Stop agent* works and the microphone is assigned to Claude.
- The Claude Code texts used to recognise recording, dialogs and work can be changed in `config.json` (`wake.screen_text`) when Claude Code changes its interface.

### A window like a phone screen

- **Compact layout** (440×780 by default): avatar, name and coloured status on top, a big **Talk** button below.
- **Animated Achaja avatar** — breathes and blinks while waiting, sound waves while listening, orbiting dots while thinking, a moving mouth while speaking, an orange glow when waiting for your decision.
- **Live strip** — while recording it shows the text Claude is transcribing; while working it shows what Claude is doing right now (e.g. *Reticulating… (4s)*) and the status counts the time (*Thinking… 0:42*).
- **Terminal tab** — a live view of the hidden Claude console including the last 300 lines of history, with ↑ ↓ Enter Esc 1 2 3 keys for its dialogs. Because of it the real console window no longer pops up on permission prompts by default (`app.show_console_on_prompt`).
- **Agents tab** — the agent list on top, the selected agent's progress below.

## [0.6.0] - 2026-10-20

*new look, light and dark theme*

### A fresh window

- **Light and dark theme** with one violet palette, rounded buttons, fields, tabs and scrollbars. By default the theme follows Windows and switches live; in dark mode the title bar is dark too. Choose it in the wizard (*Window appearance*) or with `app.theme` in `config.json`: `auto`, `light` or `dark`.
- **Conversation as chat bubbles** — yours on the right, Achaja's on the left, the spoken part marked ♪ in the same bubble. Right-click a bubble to copy it. An empty conversation shows a welcome screen, and the input box highlights when focused.
- **Pulsing status indicator** while Achaja is recording, working, speaking or waiting for approval. **Talk** is the main button; the menu moved under **☰** (or F10).
- **Agents on cards** — a working agent has a green dot and its running time, and the tab shows how many agents are working.
- **Log** with dimmed times and errors in red.
- The settings wizard has the same look, a *Step X of Y* header and a progress bar.

### Updates

- Achaja now checks GitHub Releases **every 15 minutes** (first check 20 seconds after start). A new version shows a full-width banner with an **Install now** button.

## [0.5.0] - 2026-10-14

*Achaja.exe, one window, automatic updates*

### Achaja is now a normal Windows program

- **`Achaja.exe`** with its own icon starts Achaja — **no console windows** anymore. The Claude Code session runs in a hidden console that shows up by itself only when Claude asks for your approval, and hides again afterwards.
- **One window** with three tabs: **Conversation** (your prompts and Achaja's answers, the spoken part marked ♪, and a box to type instead of talking), **Agents** (live progress and the final report of every project agent, *Stop agent*), **Log**. A status line shows listening / recording / working / speaking / waiting for approval, with **Talk** and **Pause listening** buttons.
- **Tray icon** — closing the window keeps Achaja running; *Quit* also closes the hidden session. If the session dies, it restarts and continues the same conversation.
- **Smoother listening** — keys and screen reads go to the hidden console from inside the app instead of starting a helper Python process every second.
- **Agents no longer open their own windows** — their progress is in the *Agents* tab.

### Automatic updates

- Achaja checks GitHub Releases 20 seconds after start and then every 6 hours (or *Achaja → Check for updates*), downloads the new installer in the background (size and SHA-256 checked) and **installs it when you quit Achaja** — or right away with *Install now*, after which it starts again. Modules, settings and data are kept.
- By voice: "check for updates", "update yourself" (Achaja asks first).

### Settings

- *Achaja → Settings…* opens the step-by-step wizard (also `Achaja.exe --settings`), now with update and window options; *Edit the configuration file* opens `config.json` in Notepad. Saving either one restarts the listener with the new settings.

## [0.4.0] - 2026-10-07

*listener in sync with Claude Code*

### A listener that knows what Claude Code is doing

- **Reads the Claude Code screen** — before pressing Space the listener checks the status bar for `● REC`, and it follows along when recording stops or starts without it. No more listener and Claude getting out of step.
- **Reliable submit and cancel** — the end word sends with Enter when Claude has already stopped recording; *cancel* / *new conversation* press Esc only while recording, so they never interrupt Achaja's work.
- **Fewer false wake-ups** — the wake word counts only in finished utterances, with a minimum confidence per word (`wake.wake_confidence`) and spoken on its own (`wake.wake_isolated`).
- **"Słucham" / "Yes?" after the wake word** (`voice.wake_replies`) — played instantly from a trimmed clip in memory; recording starts only after it, so the reply never ends up in your prompt.

[Unreleased]: https://github.com/Banzamel/achaja-va/compare/v0.25.0...HEAD
[0.25.0]: https://github.com/Banzamel/achaja-va/compare/v0.24.0...v0.25.0
[0.24.0]: https://github.com/Banzamel/achaja-va/compare/v0.23.2...v0.24.0
[0.23.2]: https://github.com/Banzamel/achaja-va/compare/v0.23.1...v0.23.2
[0.23.1]: https://github.com/Banzamel/achaja-va/compare/v0.23.0...v0.23.1
[0.23.0]: https://github.com/Banzamel/achaja-va/compare/v0.22.1...v0.23.0
[0.22.1]: https://github.com/Banzamel/achaja-va/compare/v0.22.0...v0.22.1
[0.22.0]: https://github.com/Banzamel/achaja-va/compare/v0.21.0...v0.22.0
[0.21.0]: https://github.com/Banzamel/achaja-va/compare/v0.20.6...v0.21.0
[0.20.6]: https://github.com/Banzamel/achaja-va/compare/v0.20.5...v0.20.6
[0.20.5]: https://github.com/Banzamel/achaja-va/compare/v0.20.4...v0.20.5
[0.20.4]: https://github.com/Banzamel/achaja-va/compare/v0.20.3...v0.20.4
[0.20.3]: https://github.com/Banzamel/achaja-va/compare/v0.20.2...v0.20.3
[0.20.2]: https://github.com/Banzamel/achaja-va/compare/v0.20.1...v0.20.2
[0.20.1]: https://github.com/Banzamel/achaja-va/compare/v0.20.0...v0.20.1
[0.20.0]: https://github.com/Banzamel/achaja-va/compare/v0.19.7...v0.20.0
[0.19.7]: https://github.com/Banzamel/achaja-va/compare/v0.19.6...v0.19.7
[0.19.6]: https://github.com/Banzamel/achaja-va/compare/v0.19.5...v0.19.6
[0.19.5]: https://github.com/Banzamel/achaja-va/compare/v0.19.4...v0.19.5
[0.19.4]: https://github.com/Banzamel/achaja-va/compare/v0.19.3...v0.19.4
[0.19.3]: https://github.com/Banzamel/achaja-va/compare/v0.19.2...v0.19.3
[0.19.2]: https://github.com/Banzamel/achaja-va/compare/v0.19.1...v0.19.2
[0.19.1]: https://github.com/Banzamel/achaja-va/compare/v0.19.0...v0.19.1
[0.19.0]: https://github.com/Banzamel/achaja-va/compare/v0.18.10...v0.19.0
[0.18.10]: https://github.com/Banzamel/achaja-va/compare/v0.18.9...v0.18.10
[0.18.9]: https://github.com/Banzamel/achaja-va/compare/v0.18.8...v0.18.9
[0.18.8]: https://github.com/Banzamel/achaja-va/compare/v0.18.7...v0.18.8
[0.18.7]: https://github.com/Banzamel/achaja-va/compare/v0.18.6...v0.18.7
[0.18.6]: https://github.com/Banzamel/achaja-va/compare/v0.18.5...v0.18.6
[0.18.5]: https://github.com/Banzamel/achaja-va/compare/v0.18.4...v0.18.5
[0.18.4]: https://github.com/Banzamel/achaja-va/compare/v0.18.3...v0.18.4
[0.18.3]: https://github.com/Banzamel/achaja-va/compare/v0.18.2...v0.18.3
[0.18.2]: https://github.com/Banzamel/achaja-va/compare/v0.18.1...v0.18.2
[0.18.1]: https://github.com/Banzamel/achaja-va/compare/v0.18.0...v0.18.1
[0.18.0]: https://github.com/Banzamel/achaja-va/compare/v0.17.1...v0.18.0
[0.17.1]: https://github.com/Banzamel/achaja-va/compare/v0.17.0...v0.17.1
[0.17.0]: https://github.com/Banzamel/achaja-va/compare/v0.16.1...v0.17.0
[0.16.1]: https://github.com/Banzamel/achaja-va/compare/v0.16.0...v0.16.1
[0.16.0]: https://github.com/Banzamel/achaja-va/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/Banzamel/achaja-va/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/Banzamel/achaja-va/compare/v0.13.2...v0.14.0
[0.13.2]: https://github.com/Banzamel/achaja-va/releases/tag/v0.13.2
[0.13.1]: https://github.com/Banzamel/achaja-va/releases/tag/v0.13.1
[0.13.0]: https://github.com/Banzamel/achaja-va/releases/tag/v0.13.0
[0.12.0]: https://github.com/Banzamel/achaja-va/releases/tag/v0.12.0
[0.11.2]: https://github.com/Banzamel/achaja-va/releases/tag/v0.11.2
[0.11.1]: https://github.com/Banzamel/achaja-va/releases/tag/v0.11.1
[0.11.0]: https://github.com/Banzamel/achaja-va/releases/tag/v0.11.0
[0.10.2]: https://github.com/Banzamel/achaja-va/releases/tag/v0.10.2
[0.10.1]: https://github.com/Banzamel/achaja-va/releases/tag/v0.10.1
[0.10.0]: https://github.com/Banzamel/achaja-va/releases/tag/v0.10.0
[0.9.0]: https://github.com/Banzamel/achaja-va/releases/tag/v0.9.0
[0.8.3]: https://github.com/Banzamel/achaja-va/releases/tag/v0.8.3
[0.8.2]: https://github.com/Banzamel/achaja-va/releases/tag/v0.8.2
[0.8.1]: https://github.com/Banzamel/achaja-va/releases/tag/v0.8.1
[0.8.0]: https://github.com/Banzamel/achaja-va/releases/tag/v0.8.0
[0.7.2]: https://github.com/Banzamel/achaja-va/releases/tag/v0.7.2
[0.7.1]: https://github.com/Banzamel/achaja-va/releases/tag/v0.7.1
[0.6.0]: https://github.com/Banzamel/achaja-va/releases/tag/v0.6.0
[0.5.0]: https://github.com/Banzamel/achaja-va/releases/tag/v0.5.0
[0.4.0]: https://github.com/Banzamel/achaja-va/releases/tag/v0.4.0
