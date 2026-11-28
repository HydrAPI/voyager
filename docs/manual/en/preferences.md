# Preferences

**Edit → Preferences** opens Voyager's settings, in pages listed on the left. Changes apply at once; there's nothing to save.

## Views

- **Default View:** the view new folders open in, how they're sorted, and whether folders come first.
- **Individual Folders:** whether each folder remembers its own view and sorting, and **Forget All** to make every folder use the defaults again.
- **Zoom:** each view's zoom level, and the sizes Zoom In and Zoom Out step through.
- **List View:** whether the list shows icons beside the names.

## Behavior

- **Opening:** single click to open items, instead of a double-click.
- **Tabs:** where new tabs go, and which folder New Tab opens.
- **Split View:** let the pane under the mouse pointer take the keys and menus, after it rests there for a moment you set; which pane stays when split view is turned off; and where the extra pane opens.
- **File Operations:** show copies and moves in a window of their own, instead of the button in the location bar.
- **Trash:** ask before moving files to the trash.
- **Search:** whether a new search also looks in the subfolders (see [Searching and selecting](search.md#only-this-folder)).
- **Archives:** which archive manager Extract Here and Compress use, when several are installed.
- **Other Programs:** let programs that "show a file in its folder" start Voyager when it isn't running.
- **Scrolling:** a middle-click on empty space autoscrolls.

## Display

- **Windows 11 look:** one switch for Explorer's look as a whole: the look (colors and shapes), the icons, the navigation pane's layout, tabs in the title bar and Explorer's short dates and KB sizes. Turned on, it also downloads the Win11 icon theme with git and installs it for you (in `~/.local/share/icons`); turned off, it puts back the desktop's theme and icons, your language's dates and standard sizes, and removes that icon theme when Voyager quits (one installed for all users stays). Each of these can still be set on its own below. Most of it applies the next time Voyager starts: **Restart Now** next to the switch quits Voyager and starts it again.
- **Language:** Voyager's language (English or German), or the system's. Applies the next time Voyager starts; GTK's own dialogs follow it.
- **Icons:** Windows 11 (Voyager's own folder and drive icons in Explorer's style, with Fluent glyphs on the buttons) or the system icon theme. With Windows 11 and the [Win11 icon theme](https://github.com/yeyushengfan258/Win11-icon-theme) installed ("Win11" and "Win11-dark", or a colour variant such as "Win11-blue"), Voyager uses that theme for its folders, drives, files and the navigation pane's full-colour places, and the dark variant when your desktop theme is dark; the buttons keep the Fluent glyphs. Applies the next time Voyager starts.
- **Files:** show hidden and backup files, alternating row colors in the list view and in Rename All, file sizes in IEC units (KiB, MiB, GiB, counted in 1024s, instead of kB, MB, GB), and how dates look: informal ("Today 14:05"), your language's, or ISO (2026-11-20 14:05).
- **Icon Captions:** what shows under the names in the icon view.
- **Window:** which bars show, whether the status bar says how many items are hidden, whether the tab bar shows with one tab, text on the toolbar buttons, and which buttons are beside the path bar.
- **Location Bar:** always show the location as text instead of buttons.

## List Columns

Which columns the list view shows, and their order.

## Previews

- **Text Files:** whether a text file's icon shows its first lines (at bigger sizes).
- **Other Previewable Files:** thumbnails, up to which file size, and your own thumbnailers (see [Making Voyager yours](customizing.md#your-own-thumbnailers)).
- **Folders:** whether folders show how many items they hold.
- **Media Info:** the Media Info tab in Properties, and for which kinds of files.
- **Info Panel:** the cover file names, and what the panel shows for several items and for folders without a cover.

Thumbnails, text in icons and item counts can each be shown **always**, for **local files only** (not on network places and phones), or **never**.

## Side Pane

Which entries the Computer section shows, in which order, and the rows' height.

## Media

Mounting drives and media when they're inserted, what the eject button does, and what to do when media are inserted: see [Drives and network places](drives-and-network.md#when-something-is-inserted).

## Context Menu and Custom Actions

Which entries the context menus show and in which order, and your own entries that run commands: see [Making Voyager yours](customizing.md).

## Properties

Which tabs the Properties window shows and in which order, and which checksums the Checksums tab offers.

## Keyboard

The keyboard shortcut of every action: see [Making Voyager yours](customizing.md#keyboard-shortcuts).
