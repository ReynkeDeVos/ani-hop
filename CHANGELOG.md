# Changelog

## 0.14.1 – 2026-12-28

### Changed

- Every package ani-hop is built with is up to date. Connections to AniList now use a newer encryption library, which makes the download about 0.5 MB bigger.

### Fixed

- If the provider ever finds a show but lists no episodes for it, ani-hop keeps the episodes it already knew.

## 0.14.0 – 2026-12-28

### Changed

- Opening a show finds its source and episodes about a third sooner (0.35 seconds on a normal connection). ani-hop now searches the provider once instead of twice, unless none of the show's titles matches exactly.
- Very long lists draw as fast as short ones. With 2,000 shows, a frame takes 0.65 ms instead of 9.6.
- A poster that failed to load is tried again after a minute. Before, it stayed away until a restart.

### Fixed

- If a list failed to load while you were asked to mark an episode watched, the question went away with it, and your progress wasn't saved. Now it stays.
- Playing a show and changing its list status while its source was still being looked up played nothing, or started much later. Now it plays once the status is saved.
- ani-hop no longer freezes when AniList answers while a download waits for a sleeping disk or NAS.
- Pasting text while Continue waits for AniList stops it, as any key does.
- A search with special characters (such as "JoJo’s") no longer looks as if there were no shows when half of it failed.
- When the only show the provider finds has a new last episode, ani-hop knows it's the last one right away.
- If the download folder can't be reset, ani-hop says why instead of claiming it was.
- A download with almost an hour to go says "1h 0m left", not "60m left".
- When AniList asks for two pauses at once, ani-hop waits out the longer one.

## 0.13.0 – 2026-11-26

### Added

- Watched episodes now show their AniDB rating (from the `ani.zip` response ani-hop already fetches) on the right edge of the episode list and beside the air date in the Preview (`★ 8.6 AniDB`), styled with the terminal theme (mid gray below 8.0, yellow at 8.0+, bold yellow at 9.0+).
- An "Unwatched ratings" toggle in Settings & AniList and per show under Playback lets you show ratings on unwatched episodes too, while keeping their titles and summaries hidden. It is off by default to avoid spoilers.

## 0.12.5 – 2026-11-24

### Added

- Settings now shows a short explanation on the right for the selected option (skipping, autoplay, preloading, default audio, download folder, and AniList).

### Changed

- On a show's page, a divider sets the trailer, AniList and related shows apart from the rest.
- The ♪ Playback row on a show's page shows the show's own skipping and autoplay when it has them, and the toast for a change says when a show follows Settings again.
- The episode list's cursor also moves on when autoplay saves an episode without asking.
- Input prompts show what `enter` will do when the field is empty (such as `change ID` on an empty token, `reset` on an empty download folder, and no action on an empty search).
- Narrow terminals truncate long titles in the "Starting" pop-up cleanly and drop trailing download details from the footer instead of showing a lone ellipsis.
- Tightened wording in empty states, multi-item quit prompts, and the browser-login hint (no longer naming `xdg-open`).

### Fixed

- Autoplay and the "Starting" pop-up now work even when `mpv.conf` sets `quiet`, `really-quiet`, or `terminal=no`.
- Changing a setting on a fresh install creates the config folder first instead of failing when it does not exist yet.
- Delete confirmations scan download folders in the background instead of reading the disk while drawing, preventing UI stalls on sleeping drives.
- Deleting downloads from a multi-show selection no longer asks to delete 0 shows if the files were already removed.
- Episode summaries decode more HTML entities (smart quotes, dashes and non-breaking spaces) without double-decoding `&amp;`.
- With two ani-hop windows open, changing a setting or saving a source lookup in one no longer undoes the other's change.
- A download lock that can't be read (for example on a network folder) now counts as held, so one ani-hop no longer takes over another's queue.
- Switching AniList tokens clears the previous logged-in user immediately instead of showing stale account info while the new token loads.
- Casting with `^o` reads the show's download queue the same way the Downloads screen does, so both agree on what's queued, paused or downloading in another window.

## 0.12.0 – 2026-11-23

### Added

- A show's page has a "Watch trailer" row when AniList lists a YouTube or Dailymotion trailer for it, playing it straight in mpv without touching your progress, Continue row or watch-later position.

### Fixed

- Turning Preload next episode off while another ani-hop window already turned it off no longer fails with an OS error or leaves the toggle stuck on.
- Cached poster covers older than 60 days are removed at startup so the cache doesn't grow forever.

## 0.11.1 – 2026-11-18

### Added

- Autoplay: when an episode plays to the end, ani-hop marks it watched without asking and starts the next one. Closing mpv before the end stops it, and asks as before. So does a stream that breaks off. If marking it would change other episodes too, ani-hop asks and waits. It's off until you turn it on in Settings.
- Each show has a Playback screen on its page, with its audio, skipping and autoplay. A show's own choice says "this show only". Switch it back to what Settings says, and the show follows Settings again.
- With [catt](https://github.com/skorokithakis/catt) installed, `^o` on an episode casts it to your Chromecast, with subtitles if the show plays with them. An episode that isn't downloaded yet downloads first, as the streams don't play on a TV. Your firewall has to allow incoming connections on ports 45000–47000.

### Changed

- The show page's Audio row is now Playback.

## 0.10.13 – 2026-11-06

### Fixed

- Logging out and back in could stop ani-hop from asking to mark an episode watched. An answer meant for the earlier login said "Not saved" instead. Now only the new login's answers count.

## 0.10.12 – 2026-11-06

### Changed

- mpv's timeline marks the opening and the ending whether skipping is on or off. Before, the marks only came with skipping on.
- A show's last episode marks its ending too. It still doesn't skip it.
- Skipping starts off on a new install. If you already use ani-hop, your setting stays as it is.
- mpv no longer waits for the opening and ending times. It starts at once, and the marks and skips follow: about 0.15 seconds into a downloaded episode, and as soon as a stream has loaded. Before, a stream waited 0.1 to 0.3 seconds for them, and a downloaded episode up to 5 seconds on a network that hangs. On a downloaded episode whose opening starts right away, you may see its first moment before the skip.
- A player you set in `ANI_CLI_PLAYER` still gets the times before it starts, as it may not be able to load ani-hop's mpv script.

### Fixed

- Posters show in herdr. ani-hop didn't recognize herdr's panes, as they don't say they're in Ghostty.

## 0.10.11 – 2026-11-05

### Changed

- You can move the cursor inside what you typed in the search bar and other prompts. Typing, pasting and deleting happen where the cursor is. The keys follow bash and fzf:
  - Move by a character: ← and →, or `^b` and `^f`.
  - Move by a word: Ctrl or Alt with ← and →, or Alt+B and Alt+F.
  - Go to the start or the end: Home and End, or `^a` and `^e`.
  - Delete a character: Backspace, Delete or `^d`.
  - Delete the word before the cursor: Ctrl+Backspace, Alt+Backspace or `^w`.
  - Delete the word after the cursor: Alt+D, Ctrl+Delete or Alt+Delete.
  - Delete everything before the cursor with `^u`, and everything after it with `^k`.
- Ghostty's default Mac keys should work too: Cmd or Option with ← and →, and Cmd or Option with Backspace. They haven't been tried on a Mac yet.
- Ctrl+← no longer deletes a word. It moves back one word.
- `^w` deletes back to a space, so a whole folder path goes at once, as in bash. The other word keys stop at anything that isn't a letter or digit.
- A prompt shows its cursor once there's text in it. An empty one only shows its hint.
- While there's text in a prompt, ← and → only move the cursor. To select, press enter or `^l`. To go back, press esc to clear the text, then esc or ←.
- While there's text in a prompt, Home and End go to its start and end, not to the first and last row.
- Mark all is now `^t`, because `^a` goes to the start of the text.
- `^k` still moves up when the cursor is at the end of the text, as there's nothing after it to delete.
- `^f` still loads more shows on rankings and search results. Everywhere else it moves the cursor.
- Pasted text keeps its spaces, and line breaks in it become spaces.
- The install script only installs ani-cli if you don't have it at all. It no longer looks at the version, as ani-hop already tells you when there's a newer one. Running the script again leaves your ani-cli alone, and `ani-cli -U` updates it.
- When the script does install ani-cli, it takes the latest release instead of `master`. On Arch with yay or paru it still comes from the AUR. It no longer tries Debian's or Fedora's own package.

## 0.10.10 – 2026-11-04

### Added

- Ctrl+Backspace deletes the last word you typed in the search bar and other prompts. So do Alt+Backspace, Ctrl+← and Ctrl+W. A word stops at a space or a `/`, so a folder path doesn't go all at once. With nothing typed, `^h` and Ctrl+← go back, and on a question they always do.

### Changed

- The `ani-hop` tag is back on the main menu, so it's on every screen and no longer appears only once you leave the menu.
- An empty prompt says what typing does on its screen: "type to filter" on every list and every row, "type to search AniList" on Search, and what to paste on the login's two prompts.

### Removed

- ani-hop no longer checks which ani-cli version you have. Below 5.1 it opened the setup screen on every start, but a version number can't tell whether ani-cli still works, as the sites it uses change. It still checks that ani-cli is installed, and the install script still adds its own copy when your system's ani-cli is older than 5.1. The bottom line still shows `↑` when ani-cli has a newer release, and not when yours is ahead of it.

## 0.10.8 – 2026-11-04

### Added

- The Continue row shows its show beside the menu: the poster, your progress, the next episode and the description. Any other row shows the keys and, with a new ani-hop out, how to update, as before.

### Changed

- The Continue row stands out on the main menu, under a line of its own, and Quit steps back. Its prompt says "type to filter", as the keys aren't on screen there.
- The faint text is easier to read on every Omarchy theme, light and dark. Hints and the words at the bottom now use a mid gray instead of the theme's muted color, which is hard to read on most themes. A setting's value, like `on` or `off`, and help you have to read use main text.
- Show titles use main text, and their cover's color sweeps across once when the show comes up. Most covers' colors were too pale to read on a light theme.
- The screen lines up. The top and bottom lines start and end where the panels' text does, and what you type starts where the menu's rows do.
- The `ani-hop` tag is gone from the main menu. On other screens it starts the way back, and it now starts on the panel's border.
- Both panels have the same padding, so a poster starts on the search prompt's row, and a show's page has two more columns and two more rows for its text. The logo gets a blank row above it.
- On a wide window the list stops at about 60 columns, so what a row says on its right stays close to its name, and the preview gets the rest. A show's page stops at 110 columns, so its text stays easy to read.
- A description stays in one column: beside the poster if all of it fits, otherwise under the poster. It no longer jumps left mid-sentence.
- The key list starts under the logo instead of six columns in. The filter hint says `'exact` instead of `'word`, like the rest of that line, which names what each one does. `→` lists `^l` only, as the footer already says enter.
- Prompts no longer have a label before `❯`, as the top line and the help say what they ask for. Typing starts in the same place on every prompt. The login's top line says "AniList client ID" and "AniList token".
- The login and folder prompts have their help in the right panel, so a web address fits on one row at 80 columns and can be copied in one go.
- Clearer help on a few screens, such as "Empty resets to ~/Videos/Anime" instead of "Empty goes back to".

### Removed

- ani-hop no longer passes anything to mpv's thumbfast script, so the previews on streamed episodes from 0.10.6 are gone. They froze on one picture while you moved the mouse, and each spot you stopped on downloaded several MB. If you set `network=yes` in thumbfast's own config for them, set it back to `no`, or hovering the timeline on a stream shows an empty box. Downloaded episodes keep their previews.

### Fixed

- A message too long for the bottom line now ends in `…` instead of being cut off mid-word.
- Deleting a show right after its download ended could wrongly say a download still holds it. This was also why one of ani-hop's tests failed now and then.

## 0.10.6 – 2026-11-04

### Changed

- Your ani-hop and ani-cli versions moved from the top line to the bottom left of the main menu. A message, the player or a download takes that spot while it's there, and the versions come back after. With an update, only the ↑ stands out, followed by what's out in brackets: `ani-cli 5.1.6 ↑ (5.2 is out)`.

### Fixed

- If you use mpv's thumbfast script, its previews on the timeline now work on streamed episodes too. Turn them on with `network=yes` in thumbfast's own config. Without thumbfast, nothing changes.

## 0.10.5 – 2026-11-04

### Added

- The main menu's top line shows your ani-hop and ani-cli versions, dimmed. When one has an update, its version turns bright with an ↑. Checking ani-cli is one more request to GitHub a day, or one each start while it gets no answer.

## 0.10.4 – 2026-11-04

### Fixed

- mpv's timeline no longer calls everything after the ending "Ending". A scene after the credits or a look at the next episode now says "Episode", and so does a scene before the opening.

## 0.10.3 – 2026-11-04

### Changed

- Episodes play with hardware decoding unless mpv's config says otherwise, for smoother playback. A `hwdec` you've set stays as it is, also `hwdec=no`.
- Skipping works on more episodes, and openings land closer. ani-hop first asks the provider, whose times are for the stream you're watching and for sub or dub. It asks AniSkip, through its current API, only for what's missing, the opening and the ending each on its own. Of 584 episodes checked, 65% have times for both, up from 34%, and 82% of the newest airing episodes, up from 25%.
- A show's last episode keeps its ending, as the story can go on after the credits.
- ani-hop no longer needs `ani-skip`, and skipping needs nothing besides mpv. You can uninstall it if nothing else uses it. An mpv set in `ANI_CLI_PLAYER` that can't read ani-hop's cache folder, such as Windows' `mpv.exe`, only skips with `ani-skip`'s own mpv script installed.

### Fixed

- ani-hop no longer trusts certificates from the distrusted emSign intermediates, whose private keys are public (RUSTSEC-2026-0381, RUSTSEC-2026-0382). The fix comes with updated dependencies, among them `ureq` 3.5.1.

## 0.10.2 – 2026-11-04

### Added

- When logged in, the main menu's first row plays your next episode, so one enter does what took three. It goes on with the show you played last, or the first show on Watching with an episode out, and it's gone when neither has one. The show's page opens underneath, so closing the player lands you there. A show you paused, dropped or took off your list isn't offered.

### Changed

- ani-hop reads Watching from AniList at the start, so that row is right after watching on another device. Press enter before the answer is in and the episode starts once it is, or after 3 seconds with what ani-hop knows, though never before a save on its way is answered; enter again on the show's page plays right away. It's one more request, and without a connection the row goes by what ani-hop knows from last time.

## 0.10.0 – 2026-11-03

### Added

- Settings has "Preload next episode", off by default. Turned on, ani-hop gets the next episode's stream ready while its show's page is open, so enter starts the player at once. On a fast connection, after 3 seconds on the page, the first frame came after 1.1 seconds instead of 2.4. It uses a little more data: a few small requests to the provider, no video, also for an episode you don't end up playing. It works with plain mpv, not with a player set in `ANI_CLI_PLAYER`.

### Changed

- The main menu is easier to read. "My list ·" is gone, Search… moves up under Watching and Planning, and the rest sit under "Browse" and "Other lists". Typing "my list" still finds your lists.
- The start screen lists only the keys nothing else explains. The footer and the Preview's border name the others where they work. The download folder is in Settings.
- Lists keep a show's progress next to a long title at 80 columns: "Attack on Titan…Part 2 1/12".
- After saving an episode on an episode list, the cursor moves to the next one, so enter plays it. Saving on a show's page, Continue waits for the save, so it can't replay the episode you just marked.
- The pop-up says "opening the player" once mpv starts. It used to say "fetching the stream" until the episode showed.
- The start-up animation takes half as long, and any key ends it.
- The Preview's `ani-cli:` line only shows when it adds something: another title, or a count that differs from AniList's. A trailing "(TV)" no longer counts as another title.
- Errors stay in the footer until the next key, as one can come while the player has the screen. A success message no longer replaces one you haven't seen.
- The footer says "enter play" on a show's ▶ row, the Settings row says "log in", and the error for a missing stream is short enough for 80 columns: "no sub stream ani-cli can play".
- Quitting with the player open asks first, and closes the player. Before, it stayed open with nothing left to ask about saving the episode.
- On a mise install, the update notice says `mise up github:ReynkeDeVos/ani-hop`, and the command for missing tools leaves ani-hop to mise.

### Fixed

- An episode past a show's own count could save to the wrong entry. With AniList's parts not known yet, episode 13 of a season split 12+10 saved the first part as 12/12. The question now waits until AniList has said which part it's in, and says so if AniList doesn't answer. "Watched up to…" waits too.
- Deleting a show could cut off a download of it in another ani-hop. A show that's downloading now stays whole, and ani-hop says so.
- A resumed download could go on from another source than it started with, and leave a broken file. The queue now remembers the source. If the provider no longer has it there, the episode starts over.
- A download queue ani-hop couldn't read was deleted as if it were empty. It stays now, and ani-hop says where it is.
- `install.sh` replaced any `skip.lua` in mpv's scripts folder. One that isn't ani-skip's now stays, with a warning.
- Starting a second ani-hop could break the first one for a moment, as it rewrote the helper scripts in place. At worst, it asked to mark an episode that never played.
- A session left open for a long time could play the wrong show once the provider's order shifted. A source is checked again after 30 minutes, and a download checks its source each time it starts or resumes.
- A source picked by hand could lose to the old one after a restart, if ani-hop quit before looking it up.
- A sleeping USB disk or an unreachable NAS froze the screen on opening a show or pressing Continue, and while a download got its folder ready. Those folders are read in the background now, and the pop-up comes first.
- A stalled ani-skip could leave the pop-up up for good. A downloaded episode now plays without skipping after 5 seconds, and ani-cli gets a minute to reach the player.
- Logging out said "Logged out" even when the saved login couldn't be deleted, and the next start logged back in. Now it says it couldn't, and stays logged in.
- A show titled ".." could download into the folder above the download folder.
- Going past shows quickly made the next one wait for their lookups. A lookup now starts after a short rest and gives up once its show has left the screen. Enter skips the rest.
- Enter right after opening a show searched the provider twice. It now waits for the lookup already running, and if that fails, plays from the source it knew, without a false error.
- Saving an episode could undo a list change made elsewhere since. The save is refused now, and says where the show is: "not saved · it's on Dropped now, try again".
- Two ani-hops changing an audio choice or a picked source at once could lose one of the changes.
- A second show with the same name could take a folder that belonged to a third show.

## 0.9.0 – 2026-11-03

### Added

- A show's page has "Related shows…", to jump to the rest of its series: its seasons in story order, then, under "Also related", its other movies, OVAs and side stories. The cursor starts on the show you came from, so the season before or after it is one key away. From Attack on Titan Season 3 that's 16 shows: every season up to the final chapters, then Chronicle, LOST GIRLS and the rest. Where a row has room, it says if it's a movie, OVA or special, and the Preview always does. It's the page's last row, so ↑ from the top gets there, and it's only there when AniList links the show to another. It works logged out too. Manga, music videos and shows that only share a character stay out, and a crossover is listed without bringing the other series: One Piece doesn't list Dragon Ball Z, and Detective Conan doesn't list all of Lupin III.
- "Watched up to…" has a "No episodes" row above episode 1, which takes a show back to none watched. Until now it could go down to episode 1 and no further. It asks first ("Watched no episodes of Frieren? Unmarks 1."), starting on "Don't save". A show stays on its list, except Completed, which moves to Watching, as the question says. A split season's Part 2 goes to 0 too, or its episodes would stay marked, so it waits until AniList has said which parts there are. The row is only there while an episode is marked.

## 0.8.5 – 2026-11-03

### Changed

- When ani-cli finds no stream for an episode, ani-hop says "the provider has no sub stream ani-cli can play (none, or only on servers it can't read)" instead of ani-cli's "No sources found for sub!". Attack on Skytree is one: the provider has its only episode on a server ani-cli doesn't read.

### Fixed

- A typo in a search's first letters found nothing: "fieren" and "freiren" found no Frieren. The first six letters may now hold one typo (a letter missed, added or changed, or two swapped); before, the first three had to be right.
- An episode whose stream has no English subtitles played without any, with no word why: The Apothecary Diaries 1 is one, the provider's copy that ani-cli reads lists only other languages. When ani-cli finds no subtitles, for a stream or a download, ani-hop now gets the English ones from the provider's other server, which has the same release. If that fails too, the episode plays as before. It stays out of it where the source may number episodes differently, which could get it another episode's subtitles (chosen by hand, another length than a finished show, longer than one still airing), and for a stream in a player set in `ANI_CLI_PLAYER` other than `mpv`.

## 0.8.4 – 2026-10-30

### Changed

- Search looks like every other list: a bare "❯" prompt with the rule under it and its text where rows start. The "search" label is gone, since the header already says Search. Its filter examples line up on their first character.
- Every input (Change source, the download folder, the AniList login) draws the rule under its prompt and starts its text where list rows do.

## 0.8.3 – 2026-10-30

### Changed

- Search says what it takes in fewer words, and its filters line up like the keys on the start screen.
- Change source's prompt is "ani-cli ❯", and it says "pick the right source. ani-hop keeps your pick." When ani-cli finds nothing, it says "ani-cli: no shows found · try other words" instead of "No results found!".
- A filter that hides every row says "Nothing matches the filter". The start screen's keys list `a | b` with the other filters, and an empty list leaves its keys out.

### Fixed

- A search longer than its prompt showed only its start, and the cursor sat on the cut text: at 80 columns Change source showed "Sousou no Fri". The prompt keeps the end in view now, where typing goes.
- ← in Search with text typed left Search and lost the text. Now it does nothing there; esc still clears the text first.
- The footer offered enter, tab and ^a on lists with nothing to act on, like "No shows found" or a filter matching nothing.

## 0.8.2 – 2026-10-30

### Added

- Search says what it takes before you type: a show's name in English or Japanese, or a nickname like "aot". It also lists the filters for the shows it finds: `'titan` for an exact match, `^attack` for how a name starts, `titan$` for how it ends, `!season` to leave shows out, and `fri | aot` for either one.

## 0.8.1 – 2026-10-30

### Removed

- The "Adult shows" setting from 0.8.0. ani-cli's provider doesn't have the shows AniList marks as adult, and opening one played an unrelated show instead, like "Boku no Hero Academia: Training of the Dead" for "Boku no Pico". Searches and rankings leave them out again.

## 0.8.0 – 2026-10-30

### Added

- Settings has "Adult shows", off by default. Turned on, searches and rankings include the shows AniList marks as adult, as AniList's own 18+ setting does.
- Searches show More… past their first 50 shows, as rankings do: "gundam" has 54.
- List filters take fzf's `|`: "frieren | titan" keeps both, and "fri 2$ | 3$" keeps the second and third seasons.

### Changed

- Search finds a show through a typo or words run together, like "frieran", "onepiece" or "jujutsukaisen": when AniList finds nothing, it searches ani-cli's spelling again. A guess that doesn't start like what you typed, or has a number you didn't type, isn't shown: "jujutsu kaisen s2" doesn't show the third season.
- Search also looks for what you typed without accents, curly quotes and full-width letters: "Pokémon" finds the original series, "JoJo’s" and "Ｓｔｅｉｎｓ；Ｇａｔｅ" find their shows.
- Filtering a list finds a show by its other titles: "attack on titan" or "aot" on Shingeki no Kyojin. A filter's words can match a title and an episode summary together, like "season sleeps", and `'sleeps` finds a word in a summary too.
- Change source takes a nickname AniList knows the show by, like "aot", "fmab" or "jjk", and searches its title.

### Fixed

- Titles with ×, accents, Japanese, curly apostrophes, & or [ ] failed at the provider with HTTP 400 or a curl error, in Change source, opening, playing and downloading: HUNTER×HUNTER, Pokémon, 葬送のフリーレン, Fate/stay night [Unlimited Blade Works].
- Kaguya-sama: Love is War season 2 played season 1, the original Pokémon played Pokémon Horizons, and 86 EIGHTY-SIX played its second season. A source already saved as the wrong 86 season is checked again.
- A filter word hidden with `!` came back when an episode summary had the same text.

## 0.7.6 – 2026-10-28

### Added

- The episode list of a long show that AniList keeps as one, like One Piece, Naruto or Detective Conan, shows where each of its seasons on TheTVDB starts: "── Season 2 ──", as "── Part 2 ──" marks where a season AniList splits in two goes on. For One Piece the seasons follow its story arcs (Season 21 is Wano). Recaps and episodes TheTVDB hasn't sorted in yet stay in the season around them.

## 0.7.5 – 2026-10-27

### Changed

- Questions name what each answer does: "Keep" or "Delete", "Keep downloading" or "Stop", "Keep on list" or "Remove", "Stay" or "Quit", "Drop them" or "Resume", "Don't save" or "Save", instead of No and Yes.
- A show title too long for its row keeps its season or part: "Attack on Titan Fi…Special 2", where four seasons all read "Attack on Titan Final Seas…" at 80 columns. The current show in the header is cut the same way and no longer runs into your name.
- On a text field the footer says "enter search" or "enter save". On episodes another ani-hop has queued, where enter only says so, it leaves enter out.
- At 80 columns the audio hint says "subtitled", "no subs", "dubbed" or "dub + subs", where it said "Japanese" with or without subtitles.
- The help under text fields wraps cleanly at 80 columns.
- The download folder is rescanned in the background, and the show on screen at once, so one on a NAS or a sleeping USB disk doesn't hold up opening a screen.
- The code behind list changes, episode downloads, playing, the preview and list loading is reorganized into one part each, with tests through it. Running the tests no longer touches your own config or cache.

### Fixed

- After saving progress, Downloads showed the show's old progress again, and the next "Mark as watched" failed with "not saved · AniList has 6/12 now". A queued download also wrote back the progress from when it was queued.
- Two ani-hops marking episodes at the same moment could set the progress back on AniList. Saves now go one at a time across ani-hops, and the later one says "not saved · AniList has 7/12 now".
- Going offline, also in the middle of an episode, or starting before the Wi-Fi was up, emptied the download queue: every queued episode failed and was dropped. Downloads now pause and keep their queue: "Paused downloads · can't reach hianime.at · enter on a queued episode resumes them".
- A save still running while you logged out and in as someone else changed the new login's screens.
- Starting an episode again while its first player was still open could end the second start's pop-up when the first player closed.
- A mistyped AniList client ID blocked logging in, with no way to enter another one. Enter on the empty token field now goes back to the client ID step.
- A download that ended just as it was stopped could print "kill: No such process" over the screen.
- A cache folder ani-hop can't write to stopped it with Rust's debug output. It says "ani-hop: can't write to ~/.cache/ani-hop: Permission denied" now.
- A filter for how a title starts or ends with a capital letter, like `^Attack` or `Titan$`, found nothing unless it was the whole title. A word filter like `'Horizons` or `!Horizons` missed the word at the very end of a title or episode summary with an accent in it, like "Pokémon Horizons".
- A question too long for a small terminal, like "Mark episode 6 of … as watched?" with what saving also changes, was cut after six lines. It now uses the lines it needs, and the whole width when it doesn't fit beside the preview.

## 0.7.0 – 2026-10-26

### Changed

- "Remove from list" asks first, starting on No: it takes the show's progress and score off AniList, and a stray enter or → did that at once.
- Downloads shows each show's progress as AniList has it now, not as it was when the show was downloaded, and it lists the shows downloaded before the download folder changed. A show keeps its folder, also for new episodes, and the download folder setting says so.
- Deleting the downloads of several shows lists the files that go, under each show's folder.
- A queued download whose source ani-hop knows checks it with one ani-cli search, as playing does, instead of up to five.
- At 80 columns the settings show whether skipping openings and endings is on, and a hint too long for its row is left out instead of ending mid-word ("not l…", "loses pr…").
- A show that isn't out yet doesn't search ani-cli anymore and doesn't end in a red "no match" error. Its page leaves out "Play episode 1" (also when AniList has no date for it yet) and says "not out yet" on "Episodes…", its episode lists open at once and say "Not out yet", and downloading several shows leaves it out. A list cached before a show started airing says "Airing" for it. When ani-cli finds nothing for a show with only its first episode out, the error says new shows can take a day.
- The code behind episode progress, downloads, sources, lists and posters is reorganized into one part each, with tests through it. Nothing else changes on screen.

### Removed

- The Nix flake is for Linux only, NixOS and Nix on other distros. On macOS, Homebrew installs ani-hop.

### Fixed

- "Download unwatched episodes" of a season AniList splits in two, like Attack on Titan Season 3, downloaded the episodes watched in its second part again.
- Two shows with one name, like a remake, shared a download folder, so one's episodes counted as the other's. The second one's folder gets its AniList id now.
- Two ani-hops could download the same episode into the same files at once and spoil both. The second one says "another ani-hop is downloading it".
- A download the queue couldn't save (a full disk, a folder without write access) still started and was gone after quitting. It says why and isn't queued. Resuming the downloads of an ani-hop that's gone saves them in this one's queue before the old queue goes, so a crash in between loses nothing.
- A source picked with "Change source…" while ani-hop was still looking the show up was replaced by what that lookup found, and picking the second of two equal titles (Hunter x Hunter, 1999 and 2011) picked the first.
- Searching for something like "-D" ran one of ani-cli's options, which clears its history, instead of searching.
- "Episode 5 airs in" from a list cached a while ago could be in the past ("0h -30m"), and "Continue with" left out an episode that aired since. Air times are kept as a date now; a list cached before shows them once it's refreshed.
- Logging out while the login was still being checked logged back in, and a check of an old login could log out a new one.
- A cover cut short on disk (a crash while it was saved) never showed. It's fetched again.
- Two ani-hops saving the same file at once could lose one of the saves, and a crash while saving the login lost it. Each save now writes a file of its own and swaps it in.
- A removal from the list that failed said "not saved", and its answer closed another show's List status screen when that was open.

## 0.6.16 – 2026-10-26

### Added

- An episode's preview says when it first aired, like "aired 15 Dec 1999". The date comes from ani.zip, like the episode's title and summary. Episode info cached before this is fetched again once, and still shows while ani.zip can't be reached.

### Changed

- The show information is shorter:
  - Only the main studio, like "Fall 2023 · MADHOUSE". Shows from your lists and a season's second part listed every company involved, seven for Frieren.
  - On an episode list, the selected episode comes right under the show's titles and list status; score, season, studio and genres are on the show's page. At 80×24 the episode's summary was below the fold.
  - An unwatched episode shows "Episode 13" and when it aired, instead of "not watched yet, so no summary".
  - A season split in two says "Episodes 13–22 are Part 2", as the episode list's line calls it.
  - The ani-cli line leaves out the source's title when it's the show's own ("ani-cli: 28 episodes"), so a different one, like a wrong match, stands out.
  - "1 episode", not "1 episodes", and a movie's count is left out. A wrapped line no longer starts with "·", and a genre like "Slice of Life" stays on one line.
- The progress question says what else Yes changes in the question itself, like "Watched up to episode 5 of Attack on Titan Season 3? Unmarks 6–12 and moves it to Watching.", as the hint beside Yes was cut off. Yes says what it saves.
- Without a connection, errors read "Can't reach AniList" and "ani-cli: can't reach hianime.at" instead of a system error and a cut-off address. A show ani-cli doesn't find says "no match for this show".
- List hints drop whole parts instead of cutting a number ("0/24", not "0/2…"), fixed menus have no item count, and the footer says "enter play" on an episode list and has no "esc back" on the main menu. Settings says "Default audio…", a save says what it saved ("Saved Frieren · Completed · 28/28"), and the start screen says where downloads go.
- On the start screen, → is the select key, with enter and ^l beside it, as ← is the back key.

## 0.6.15 – 2026-10-26

### Changed

- The keys on the start screen are grouped by what they're for, one action per row: moving, selecting and going back come first (← or ^h goes back, enter, → or ^l selects), then filtering, where esc clears the filter before it goes back, then marking and the rest. The descriptions are easier to read, shift ↑↓ for scrolling the preview is listed, and ^f reads "load more shows". On a short terminal with an update notice, the logo makes room so no key is cut off.

## 0.6.14 – 2026-10-26

### Added

- "Watched up to…" on a show's page lists its episodes, and picking one saves your AniList progress up to it. That marks many episodes watched at once, or unmarks them when you pick an earlier one. AniList keeps one count per show, so an episode always counts as watched together with every one before it.

### Changed

- The question after an episode says when Yes also counts earlier episodes as watched, and then starts on No. Watching the latest One Piece episode on a show not on your list said only "saves 1180/?", and Yes marked all 1180 episodes watched; it now says "saves 1180/? · counts 1–1179 too". In "Watched up to…", an earlier episode says what it unmarks, like "unmarks 6–12", and starts on No too.

## 0.6.13 – 2026-10-26

### Fixed

- A show whose Japanese title finds only other shows at ani-cli got one of those: Fullmetal Alchemist and Fullmetal Alchemist: Brotherhood (Hagane no Renkinjutsushi) got Arpeggio of Blue Steel and its single episode, Neon Genesis Evangelion got Sonic Soldier Borgman 2. When none of a search's results has the show's title, ani-hop now searches its English title too and takes the result that has it. A show picked this way before gets its source again the next time it's opened.

## 0.6.12 – 2026-10-26

### Added

- A Nix flake, for NixOS and for Nix on Linux and Apple-silicon Macs: `nix profile add github:ReynkeDeVos/ani-hop` installs ani-hop with ani-cli, mpv, yt-dlp, ffmpeg and ani-skip, and NixOS or Home Manager can take it as a flake input. When a new release is out, ani-hop installed this way shows `nix profile upgrade ani-hop`, `nix flake update ani-hop` and a rebuild, or `nix run --refresh`, instead of a `cargo install` line.

## 0.6.11 – 2026-10-26

### Changed

- On an episode of a season's second part, like episode 13 of Attack on Titan Season 3, the preview shows that part: its poster, title, facts, list status and description. Its episodes' summaries still stay hidden until watched. The line saying which episodes are the second part's is only on the show's page now, since the episode list's "Part 2" line says it there.

## 0.6.10 – 2026-10-26

### Changed

- In a season AniList splits in two, like Attack on Titan Season 3, the preview's "Episodes 13–22 are … Part 2" stays a plain line, and the second part's list status gets its own line under it, shown on that part's episodes and on the show's page. The first part's status stays on every episode. In the episode lists, a faint line saying "Part 2" sits between episodes 12 and 13.
- The question after an episode says what Yes saves, like "saves 3/12", "saves 12/12 · moves it to Completed" or "saves 1/10 to Part 2 · adds it to Watching".

### Fixed

- The second half of a special that ani-cli splits in two, like the Attack on Titan Final Chapters specials (one episode each on AniList, two at ani-cli), didn't ask to be marked watched, so answering No after the first half left no way to mark it in ani-hop. An episode past what AniList counts for a show now asks too, and saves the show's last episode (1/1 here), never more.

## 0.6.9 – 2026-10-26

### Fixed

- A season that AniList splits in two but ani-cli lists as one show, like Attack on Titan Season 3 (22 episodes at ani-cli, 12 and 10 in two parts on AniList), had no titles or summaries past episode 12. Marking one of those episodes watched also saved a progress like 22/12 on the first part and took it off Completed, and moving it back to Completed made AniList cut that progress to 12, so episodes 13 to 22 showed as unwatched again. Those episodes now belong to the second part on AniList, once it has finished airing: they get its titles and summaries, count as watched as far as its progress goes, and marking one watched saves it there, so episode 13 is episode 1 of Season 3 Part 2. The preview says which episodes are the second part's, and "Continue with" goes on into it. An episode past a show's count that isn't in such a part, like a recap ani-cli has as episode 13 of 12, doesn't ask to be marked watched anymore.

## 0.6.8 – 2026-10-24

### Fixed

- A show's description was cut off at the bottom of the preview without a sign, which a zoomed-in terminal made easy to hit. It now starts beside the poster, in the rows under the facts that stayed empty, and goes on full width below it, so it fits whole far more often. When it still doesn't, the preview's border says "shift↓ read on": shift+↓ and shift+↑ page through the preview like fzf's, and the next show starts at its top. An episode's summary and a show's facts aren't cut off beside the poster anymore either.

## 0.6.7 – 2026-10-23

### Changed

- A download says only how far along it is and how long the rest takes, like "18% · 2m left", the same through yt-dlp and ffmpeg, or "18% · retrying" while yt-dlp retries a piece. Before, it showed yt-dlp's whole line with its size estimate, speed and piece count. The footer starts with that, then the episode and how many more are queued.

### Fixed

- A download that went on after a pause, quitting or a crash could get stuck on "Got error: HTTP Error 416: Range Not Satisfiable. Retrying fragment …", forever. yt-dlp can't go on with a piece it had written whole but not renamed yet when it stopped, and its retry asks the same way again. ani-hop now deletes the pieces yt-dlp was writing before it goes on, so they're fetched again whole (at most 16, a few MB each); the finished ones stay. A download stuck like this gets going again with pause and resume.

## 0.6.6 – 2026-10-23

### Added

- Downloads can be paused: enter on the episode downloading offers "Pause downloads" first, then "Stop downloading". Paused, it keeps what it got and nothing else starts; enter on any queued episode offers "Resume downloads". → twice pauses, → twice again resumes. A chooser whose choice went away meanwhile, because the episode finished, goes back to the list instead of offering something else under the cursor. Queuing an episode resumes too, and quitting while paused doesn't ask, since the next start offers to resume them. A download through yt-dlp goes on from where it was. One through ffmpeg (ani-cli's choice for shows whose audio is a separate track) starts that episode over, so pausing it asks first, like stopping.
- A download through ffmpeg shows how far along it is, like "93% · 26:16 of 28:13", instead of only "26:16 so far".

### Changed

- Stopping a download that got something asks first, with the cursor on No, and says how much it deletes. Taking an episode that hasn't started out of the queue still needs no question, since nothing is lost.
- "Another ani-hop has it queued" instead of "is downloading it", since that one may be paused.

## 0.6.5 – 2026-10-23

### Added

- Downloads can be stopped: enter on a queued or downloading episode takes it out of the queue and deletes what it got so far.

### Changed

- "Download episodes…" and "Delete downloads…" are one "Downloads…". It lists every episode with its state (not downloaded, queued, downloading with its progress, on disk with its size), and enter does what that state allows: download, stop, or delete after asking. Marked episodes in different states ask which. What's on disk or queued is never downloaded again, also when a whole show is queued, and an episode another running ani-hop has queued says so.
- Episodes… shows which episodes are queued and how far the one downloading got.

### Fixed

- Shows whose audio comes as a separate track, like Cyberpunk: Edgerunners 2, downloaded without sound. ani-cli after 5.1 fetches that track ([pystardust/ani-cli#1967](https://github.com/pystardust/ani-cli/pull/1967), not in a release yet) through ffmpeg. ani-hop now has that download written to a `.part` file like yt-dlp's, so one cut short by quitting, a dropped connection, or with parts ffmpeg reports missing or broken, is downloaded again instead of kept as finished, and shows how far it got. With an older ani-cli, such an episode is deleted and reported as having no sound instead of kept silent.
- The download line in the footer ends in "…" before the key hints instead of running into them.

## 0.6.4 – 2026-10-23

### Added

- ^f loads the next page of Trending now, Top rated and All-time popular from anywhere in the list, not only through "More…" at its end.

### Changed

- Trending now, Top rated and All-time popular stay cached for an hour with every page loaded through More…, so opening one again sends AniList no request. Before, only the first page was kept, for 2 minutes.
- Empty lists say so, and errors say what failed: "Can't reach AniList (…)", the show that wasn't saved, the episode that didn't play, Change source… when ani-cli can't find a show.
- The resume question says No deletes the partial files. Marking an episode watched says when that adds the show to Watching or moves it to Completed.
- Each thing is said once: the screen's name in the breadcrumb, the AniList state in the header, an episode's start in its pop-up. Input screens no longer list keys that don't apply there.
- "Default audio…" and "Audio for this show…" are now "Audio…", so the chosen audio fits. Footer keys follow the screen (esc clear, enter download), cut titles end in "…", and setup shows the full command it runs and marks ani-skip and posters as optional.

### Fixed

- A download folder or source title with wide characters, like the Japanese `~/ビデオ`, no longer crashes the app at around 80 columns.
- A toast too long for the footer takes the whole line until it fades, instead of being cut off by the key hints.
- Going back from the screen for several marked shows keeps their marks.
- Pasting the client secret instead of the client ID is refused; before, it blocked the AniList login until the saved ID was deleted by hand.
- Starting offline no longer says the AniList login failed.

## 0.6.3 – 2026-10-22

### Changed

- The install line takes ani-cli and ani-skip from your distro where it has them new enough, so they update with the system: on Arch from the AUR through yay or paru, installing only what's missing. Debian, Ubuntu and Fedora have no recent enough ani-cli yet, so there they still come from upstream. Copies an earlier run put into `~/.local/bin` are removed when the package replaces them, and so is a second copy of the skip script for mpv.

## 0.6.2 – 2026-10-22

### Fixed

- Running the install line again no longer upgrades the whole system on Arch: it installs only the packages that are missing, so an update just replaces ani-hop, ani-cli and ani-skip. Omarchy, which allows system upgrades only through `omarchy update`, stopped the old script.
- "Install missing packages" no longer upgrades the system on Arch either, and on Omarchy the update hints say `omarchy update` instead of `yay -Syu`.

## 0.6.1 – 2026-10-22

### Fixed

- Search works while AniList is down: when AniList's search fails, ani-hop searches through ani-cli instead and lists what it finds, so you can still open a show, play and download episodes. These shows have no poster, details or AniList progress sync, which their preview says. Shows with the same title are listed apart, as "Hunter x Hunter" and "Hunter x Hunter (2)", and each plays the one you picked. Downloading one never replaces the poster and details Downloads keeps for an AniList show.
- A show whose title appears twice on ani-cli's provider stays on the entry it was matched to, instead of switching to the other one on a later start.

## 0.6.0 – 2026-10-21

### Added

- One line installs ani-hop on Debian/Ubuntu, Fedora and Arch: `curl -fsSL https://raw.githubusercontent.com/ReynkeDeVos/ani-hop/main/install.sh | sh`. mpv and ffmpeg come from the distro, ani-cli and ani-skip from upstream, so `ani-cli -U` keeps ani-cli current. Running it again updates everything. On Fedora it offers RPM Fusion, without which most episodes don't play.
- Ready-made builds for Linux (x86_64 and ARM) and Apple-silicon Macs with every release, also in a Homebrew tap (`reynkedevos/tap/ani-hop`).
- Runs on macOS: the AniList login opens in your browser, two ani-hops running at once keep their downloads and posters apart, and downloads go to `~/Movies/Anime`.
- The setup screen says when ani-cli is older than 5.1, which ani-hop needs, and offers the right update command. The start screen shows when a new ani-hop is out and how to update it, checked at most once a day.
- Licensed under GPL-3.0-or-later. Release archives include the licences of the libraries inside.

### Changed

- Episodes play in mpv unless `ANI_CLI_PLAYER` says otherwise. ani-cli would pick IINA on macOS and Windows' mpv.exe under WSL.
- "Install missing packages" works beyond Arch: other distros get the install line, macOS gets Homebrew.
- ani-skip is optional: without it episodes play without skipping, instead of failing, and the setup screen no longer comes up at every start.
- Two ani-hops running at once now recognise each other through a lock file instead of /proc. Quit a running older ani-hop before starting this one, or the new one offers to resume its downloads.

## 0.5.0 – 2026-10-20

### Changed

- Settings and cache files are written atomically, so quitting or a crash mid-write can't leave a broken one. Internal cleanup otherwise; nothing changes in use.

## 0.4.1 – 2026-10-19

### Added

- Trending now, Top rated and All-time popular go past the first 50 shows: "More…" at the end of the list loads the next 50, with a spinner right on it while it loads, and the cursor lands on the first new one. A page loads only when you pick "More…", so AniList gets one request per page.
- "Download folder…" in the settings sets where new downloads go (`~` works, empty goes back to the default). It wins over `ANI_CLI_DOWNLOAD_DIR`; shows already downloaded stay in the old folder.

### Changed

- Audio has four choices: Japanese with or without English subtitles, and the English dub with or without them. Pick from a list: "Default audio…" in the settings, "Audio for this show…" on a show's page. Hidden subtitles are still loaded, v in mpv shows them. "English dub" now means without subtitles; before, mpv showed them anyway. Downloads remember whether they are the dub, so an episode downloaded in Japanese keeps its subtitles after the show is switched to the dub.

- Download folders hold only the episodes and their subtitles. What ani-hop keeps about a downloaded show is in `~/.config/ani-hop/downloads.json` now.

- The number above a list is just how many entries it has. Only while you type a filter does it show how many of them match, like 3/100.

### Fixed

- Deleting the downloads of several marked shows removes only what ani-hop downloaded. A folder of your own with the same name keeps its other files.
- A show that is also in one of your custom AniList lists no longer appears twice in its status list.
- Marks stay on their shows when a list updates in the background, instead of moving to whatever is now in that row.

## 0.4.0 – 2026-10-19

### Added

- Audio: Japanese with English subtitles or the English dub, the two the provider has. Set it for all shows in the settings and for a single show on its page; a show only keeps its own choice while it differs from the one for all. Streams and downloads both follow it, and a queued download keeps the audio it was queued with. When an episode has no dub yet, the stream falls back to subtitles; a download reports it instead. Without a choice, ani-cli's `ANI_CLI_MODE` decides.

- `ani-hop --version` prints the version. Any other argument prints a short usage instead of opening the UI.

### Changed

- Skip openings and endings, audio and the AniList login moved from the main menu into "Settings & AniList…". The switches there flip with enter and →; ← goes back, as in every sub menu.
- Episode summaries, alternative titles and watched episodes in lists are easier to read: faint main text instead of the theme's muted gray. The key hints stay muted, and the selected row is always at full contrast.

## 0.3.2 – 2026-10-19

### Added

- Watched episodes show their title in the episode list and their summary next to the show's details, so you can find one again by what happens in it. The filter searches the summaries too, word by word. Episodes you haven't watched stay blank, so nothing spoils. The texts come from ani.zip, one request per show, cached on disk.

### Changed

- ← and ctrl+h flip "Skip openings and endings" as well, like enter and →.
- The help on the start page lists the arrows and ctrl+h/j/k/l in one line.
- "Why ani-hop" in the README is a table and mentions herdr.

## 0.3.1 – 2026-10-19

### Added

- → and ctrl+l select, like enter; ← and ctrl+h go back.

## 0.3.0 – 2026-10-18

### Added

- Pressing enter on an episode pops up a box at once: the episode, what it is waiting on and a running bar, until mpv shows it.
- Watched episodes (up to your AniList progress) are marked with a ✓ and dimmed in the episode, download and delete lists.
- "Skip openings and endings" in the main menu switches ani-skip on and off, for streams and downloaded episodes alike.

## 0.2.0 – 2026-10-18

### Added

- Unfinished downloads come back. If ani-hop quits, crashes or its terminal closes while downloads are running, the next start asks whether to resume them. Yes continues where yt-dlp stopped; No removes the partial files.
- Starting an episode shows what it is waiting on (searching ani-cli, checking the source, fetching the stream, opening the player) right on the episode and in the status bar, then `▶ playing` once mpv is up.

### Fixed

- Quitting during a download no longer leaves ani-cli's ffmpeg fallback running in the background, writing a partial episode that looks finished.
- Pressing enter again while an episode is starting no longer opens a second player.
- A download whose source lookup fails no longer leaves the "left" counter stuck, so quitting doesn't ask about downloads that aren't running.

## 0.1.0 – 2026-10-18

First release: trending, top rated and search with posters in Ghostty and kitty, streaming and bulk downloads through ani-cli with ani-skip, AniList lists and progress sync, fzf-style menus.
