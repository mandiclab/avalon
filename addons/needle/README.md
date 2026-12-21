# Needle

An addon that comes with [avalon](https://github.com/mandiclab/avalon): while a game is
chosen on the home row, its own music plays.

No music comes with it. You add the songs yourself, from games you own.

## Adding music

Every installed game gets a folder in the addon's `music` folder by itself,
named after the game as avalon shows it, with three folders inside:

    music/Grand Theft Auto San Andreas/theme/         the game's theme songs
    music/Grand Theft Auto San Andreas/soundtrack/    the rest of its music
    music/Grand Theft Auto San Andreas/user tracks/   your own songs for it

To get there: in avalon open **Addons**, choose Needle, open its options
(the three lines) and pick **Open folder**. Case, spaces and punctuation in a
folder's name do not matter. FLAC, MP3, OGG, OPUS, WAV and M4A all play. New
music is picked up when you come back to avalon.

## How it plays

- Choosing a game plays its themes first, then its soundtrack, then the user
  tracks (each in name order), then starts again from the themes.
- The addon's options have four squares: **Theme**, **Soundtrack** and
  **User tracks** (each on at first; off leaves those songs out) and
  **Shuffle** (off at first: every song that may play, mixed anew each time
  the game is chosen and every round). A change leaves the song playing to
  finish.
- Music fades in (1.5 s) when its game is chosen, at 40% volume, and fades out
  (1 s) when another one is.
- Songs follow each other back to back. Silence at the start and end of a file
  is skipped (files over 15 minutes play as they are).
- While a game runs, or avalon is not in front, the music fades out; it carries
  on where it was when avalon is back.

## In avalon's player

Needle gives all of it to avalon's music player (View, or M): what is
playing and how far, and every game's songs.

- **A** on a song plays it and pins it: that game's music plays on, whatever
  game is chosen, until it is paused and another game with music is chosen.
- **X** pauses and resumes, **LB** / **RB** go back and on (back within the
  first 3 seconds of a song goes to the one before, later it starts it again).
- Titles, artists and pictures come from the songs' own tags; a song without a
  title shows its file name.

## Install

It comes with avalon (not with its Steam edition): there is nothing to
install, only a switch in Settings → Addons. To work on it, start avalon from
its source and choose this folder under Install addon → From this computer.
