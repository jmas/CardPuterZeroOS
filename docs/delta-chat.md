# Delta Chat

`cpz-delta-chat` is Delta Chat for the CardputerZero, an SDK app with its own
binary. It talks to Delta Chat's own core through `deltachat-rpc-server`,
which runs as a child over JSON Lines. The app draws the Gh0st look with the
SDK's pages, bars, lists, forms and dialogs.

## Setup

The first screen offers two ways to start:

- **Create chatmail account** lets the core pick the fastest chatmail relay
  and make a free address there.
- **Use an email address** asks for an address and password, then lets the
  core autoconfigure IMAP and SMTP. Chatmail and ordinary mailboxes work.
  The address goes on Enter to the password field; Tab moves between the
  fields and Alt shows the password.

Once configured, the app starts I/O and shows the chat list. The top bar says
`Offline` while the core cannot reach the mail server; it says nothing while
connected.

## Chats

The chat list shows each chat's name, last message or summary and a count of
fresh messages on the right. Each chat shows its `profileImage` from the core
when one is set: a rounded 24 px tile decoded from PNG or JPEG and cached by
path. Without a picture, or when it cannot be decoded, the tile falls back to
the chat's first letter on the core's chat color (`#00rrggbb`), which is the
same OKLCh color Delta Chat desktop uses and is parsed from its last six hex
digits. A stable hash color derived from the name and id is used only when the
core gives no color at all. A contact request is tagged
`New`. Enter opens the selected chat.

The action bar and menu:

| Where | Key | Does |
|---|---|---|
| Chats | `Enter` | Open the selected chat |
| Chats | `5`, `n` | New chat: an email address or a Delta Chat invite link |
| Chats | `6`, `g` | New group |
| Chats | `7`, `m` | Mark all chats read |
| Chats | `r` | Reload chats |
| Chats | `i` | Show your invite QR code; Esc closes it |
| Invite | `C` (Shift+C) | Copy your invite link to the shared clipboard |
| Chats | `p` | Edit your profile: name and photo |
| Chats | `a` or Account | Accounts: switch, add or sign out |
| Chats | `u` or Start automatically | Toggle autostart at boot and after install |
| Chat | `Enter` | Write a message |
| Chat | `Up`, `Down`, `PgUp`, `PgDn`, `Home`, `End` | Scroll the history |
| Chat | `5`, `w` | Write a message |
| Chat | `7` (single) or `6` (group), `t` | Send a file from the file chooser |
| Chat | `e` | Pick an emoji and put it in the message field |
| Chat | `R` (Shift+R) | React to the last message from another user; pick the same emoji again to remove it |
| Chat | `C` (Shift+C) | Pick a message and copy its text to the shared clipboard |
| Composing | `Ctrl+E` | Pick an emoji at the caret |
| Chat | `i` | Open the chat profile: large avatar and details |
| Chat | `o` | Open the chat's Files list |
| Group | `7`, `a` | Add a member by email address |
| Files | `Enter` | Open the selected file, downloading it first if needed |
| Files | `s`, `6` | Save the selected file to a chosen place |
| Group | `6`, `m` | Mark this chat read |
| Chat | `r` | Reload messages |
| Chat | `6`, `l` (group) or `6`, `d` (single) | Leave or delete the chat, after holding 7 |
| Any chat | `Esc` | Back to the chat list |

**Emoji.** The Emoji screen (`e` in a chat, or `Ctrl+E` while writing) shows
the 1396 named single-codepoint color emoji from the grid, common ones first.
The arrows move the rounded frame, PgUp and PgDn move a page, Home and End jump
to the ends, and Enter inserts the selected emoji into the message at the
caret and returns to the composer. `s` or `Find` searches by emoji name; Esc
clears the search and returns to the full grid. Emoji draw in color from
Twemoji pictures in `/usr/share/APPLaunch/share/emoji/twemoji.pack`, 32 px
PNGs packed with a codepoint index and cached after decoding. A glyph the
pack lacks falls back to the monochrome Noto Emoji font at
`/usr/share/APPLaunch/share/font/NotoEmoji.ttf`, then to CJK. Emoji from other
clients show in messages, chat summaries and the composer. Variation
selectors and ZWJ are ignored, so combined sequences show as their component
glyphs.

While writing, letters and digits type into the message field. `Esc`
cancels, `Enter` sends, and the field keeps the caret and supports
Backspace, Delete, Left and Right. New messages arrive through the core's
events and the view sticks to the newest message until you scroll up; `End`
returns to the bottom. Emoji reactions come from the core with the messages,
so they show on sent and received bubbles as rounded chips under the bubble
with their count. Your own reactions are tinted. A `ReactionsChanged` event
fetches the chat's messages again, so a reaction from a contact appears
without reopening the chat. `React to last received` (`R`, Shift+R) opens the
same emoji grid in reaction mode and sends the picked emoji to the newest
message from another user. It skips your own messages, info lines, pending
local messages and removed stuck files. Picking your current reaction again sends an empty reaction, which
removes it; picking another emoji replaces it. Help (`Fn+H`) lists the scroll
keys as Fn+F, Fn+X, Fn+L, Fn+M, Fn+K and Fn+N, the emoji grid's arrows, and
`Ctrl+E` for the emoji picker at the caret. Plain `f`, `x` and `z`/`c` keep
working for scrolling because the reaction shortcut no longer takes `x`.
`Copy message` (`C`, Shift+C) lists the chat's messages, newest selected;
the arrows choose one and Enter puts its text on the shared clipboard and
shows `Message copied`. An attachment without a caption copies its file name.

**Accounts.** `Account` in the chats menu (`a`) lists every account with its
address and state. Enter switches to a configured account, or opens setup for
one that is not configured. `Add account` creates a new account and walks
through chatmail or email setup. `Sign out` asks for a held confirmation and
removes the current account from this device, including its local chats and
keys; another account becomes current, or setup opens when none is left. The
chosen account is remembered by the core for the next start.

**Chat profile.** `Chat profile` (`i`) opens the selected chat's profile
while keeping the chat behind it. A single chat asks the core for its contact
with `get_contact` and shows the contact's 80 px avatar (PNG or JPEG, falling
back to the chat's core color and first letter), display name, address,
status, and freshness or Bot and Blocked marks. A group chat asks for its
contacts with `get_chat_contacts` and shows its avatar, name and member count.
Esc returns to the chat.

**Profile.** `Profile` in the chats menu opens your own profile. `Name` asks
for the name other Delta Chat users see; an empty name clears it. `Photo`
opens the image chooser and stores the picked picture through the core,
which scales and re-encodes it. `Remove photo` asks for confirmation and
returns to initials. Changes go through the core's config, so they sync to
your other devices.

A new chat accepts an email address or a Delta Chat SecureJoin invite link.
Invites open a short confirmation before joining. `My invite` in the chats
menu shows a SecureJoin QR code for another Delta Chat user to scan.
`Copy invite link` (`C`, Shift+C) puts the same link on the shared clipboard
and shows `Invite link copied`. Groups can be named on creation and members
added by email from the chat menu.
Delta Chat 2.x encrypts to key contacts, so a first chat with someone usually
starts from an invite QR code; an email address may need their key before
the first message sends.

**Files.** `Send file` opens the system file chooser (Files over the app) and
sends the picked file with its name through the core. The picked file appears
in the chat at once as `sending…`; the core copies it into its blob folder and
encrypts and queues it in the background, then the bubble takes the core's
message id. Received pictures, videos, audio and documents show their kind,
file name and an icon: image, video, audio or file.

Outgoing bubbles show their state: `sending…`, `sent`, `read`, or
`not sent` with the core's error. The core sends messages in order, and an
outgoing file can stay pending after the recipient already got it: one relay
address rejects or misses it, and the core keeps retrying while later
messages wait behind it.

The app handles that file. Once an outgoing attachment has been `sending…`
for 15 seconds while the account is online, it is treated as sent: the app
copies the file to
`~/.cache/gh0st-cpz-delta-chat/sent/`, removes the stuck item from the core's
queue with `delete_messages`, and shows it as `sent` from a local record in
`~/.cache/gh0st-cpz-delta-chat/ghosts.tsv`. That immediately unblocks any
text queued behind it. Later messages sent before the 15 seconds wait until
the timer clears the stuck file. If the core did deliver normally before
then, its own `sent` state is used and nothing local is created. Files shows
the file as `Sent`, and open, save and delete still work on it. `Delete file`
removes it by hand too. Reactions on a ghosted attachment are fetched from
the core with `get_message_reactions`, so a contact's reaction shows even
after the message left the core's chat list.

The Files screen (`o` in a chat, or the menu's `Files`) lists every
attachment in the chat with its size and state: `Ready`, `Not downloaded`,
`Downloading…`, `Download failed`, `Can't decrypt`, or for an outgoing file
`Sending…`, `Sent`, `Read`, or `Not sent`.

- `Enter` opens the selected file in the system app for its type, such as
  Media or Text. A copy with its original file name goes to
  `~/.cache/gh0st-cpz-delta-chat/open/<message>` before it opens. A file that
  is not downloaded yet is fetched first and opens when ready.
- `Save file` (`s` or the `Save` chip) asks where to save and writes a copy
  there. If the selected file is not downloaded yet, it fetches it and then
  saves it automatically. If the destination exists, the core refuses and
  the app says so; choose another name.
- `Delete file` (`d`) deletes the selected file message after confirmation
  (hold 7), locally and from the send queue. Delete a stuck outgoing file to
  let queued text send.

Attachments stay in the Delta Chat core's blob folder under the app's data
folder; the cache copy is only for opening.

**Autostart.** On Gh0st OS the app declares `X-Gh0st-Autostart=true`. The
shell starts it paused behind home at boot and when it is installed, so its
core begins checking messages without covering the screen. It stays running
in the background until you close it explicitly (switcher Close, Esc on the
first page, or killing it); closing it holds until the next start. Turn
`Start automatically` off in the chats menu or Settings > Apps to stop the
shell starting it. Both settings write the same `gh0st.app` config key.

**Background.** On Gh0st OS the app declares `X-Gh0st-Background=true`, so
leaving the front, locking or letting the screen go dark keeps it running
when Settings > Apps has Background on (the default). The core stays
connected and receives new messages. A message for a chat that is not in
front posts a notification (`chat-<id>`) with the chat name, sender and text;
the notice stays in Notifications and its count shows on the app tile until
the chat is opened or marked read. Turn Background off in Settings > Apps to
pause it when it leaves the front. Stock firmware ignores the flag.

## Keys and data

The app keeps its data in `~/.local/share/gh0st-cpz-delta-chat`, mode 0700,
and the sandbox locks it read-only for other apps. The Delta Chat core stores the
account database, its keys and the mailbox credentials in that folder's
`accounts` directory. The app never copies the password anywhere else.

The helper is pinned in `os/lock.json` as the static arm64 release of
`deltachat-rpc-server` v2.73.0 and installed at
`/usr/lib/cpz-delta-chat/deltachat-rpc-server`. `os/build.sh fetch` and
`os/build.sh debs` put it in the `gh0st` package; `scripts/deploy.sh
delta-chat` installs the app and helper alone, fetching the binary with
`scripts/fetch-deltachat-server.sh` when it is missing.

## Network and privacy

The app declares `X-Gh0st-Permissions=network`. Everything the core sends
goes to the user's mail servers and Delta Chat contacts: no analytics, no
tracking and no other server. Message history is fetched in batches of the
newest 100 messages and the chat list holds up to 200 chats, so memory stays
bounded on 512 MB.

The app runs while it is in front only. It doesn't start a service and has no
timers while idle. The core child exits with the app (`PR_SET_PDEATHSIG` on
Linux and SIGTERM from the page's `stop`).

## Tests and mockups

`crates/cpz-delta-chat/tests/flow.rs` drives the app against a Python stand-in
for the core in `tests/support/fake_server.py`: account setup, the email form
and its error, opening chats, scrolling, sending text and files, clearing a
pending attachment before a new text sends, the Files screen opening,
downloading and saving attachments, new chat by email, joining an invite,
groups, reactions on a sent message, sending and removing a reaction, scrolling
with the nav letters, and the menu. Unit tests decode PNG and JPEG avatar
pictures into rounded tiles, and flow tests open both the contact and group
profiles. The frames pass `gh0st_ui::lint`.

```sh
cargo test -p cpz-delta-chat
cargo run -p cpz-delta-chat --example mockups   # mockups/cpz-delta-chat
```

On a PC, the app also runs with the real core:

```sh
CPZ_DELTA_CHAT_SERVER=/path/to/deltachat-rpc-server \
cargo run -p cpz-delta-chat -- --sim frames < keys.txt
```
