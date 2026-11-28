# Android files

In the egui app, choose **Home → Android files**, or **Settings → Files & privacy → Android phone files → Browse Android files**. This is an embedded Polymath workspace.

1. Connect a USB data cable, unlock the phone, and select **File transfer / Android Auto** in the phone’s USB options. Allow file access if the phone asks.
2. Click **Refresh devices**, select the phone, then select its internal storage or SD card.
3. Double-click a folder to enter it; **Up** returns to the parent. A focused folder also opens with Enter.
4. Select a file and choose **Save to Mac**. The macOS folder picker chooses where the copy is saved.
5. **Copy to phone** chooses one local file and copies it into the displayed phone folder. **Refresh folder** updates the list afterward.

USB debugging, accounts and network access are unnecessary. Close other Android transfer applications if they hold the USB connection. A locked, unplugged or unavailable phone shows a recoverable error; reconnect and refresh. Discovery runs only on request.

Existing destination files are never silently replaced. Rename a local file before uploading if its name already exists on the phone. Downloads are staged on the chosen volume, checked for the expected length, then published without replacing existing files. Cancelled downloads remove their temporary copy. Cancelling an upload, unplugging or losing power can leave a partial new file on the phone; inspect it before retrying.

The first version copies individual files and browses folders with up to 10,000 entries. Folder-tree copying, deletion, rename and drag-and-drop are not implemented. Unsupported or missing device identities are refused instead of copying to an uncertain device. USB calls run outside the UI process and time out after 90 seconds without progress.

## Building

Run `./packaging/android-helper.sh` with a C compiler, `pkg-config` and the libusb development package available. It builds the checksum-pinned libmtp source into `artifacts/android-build`; it installs nothing globally. Normal app bundling includes the helper, replaceable dylibs and license notices. A source run finds this local helper automatically. No external Android GUI is launched.

Device-free tests cover worker errors/cancellation, path safety and preserving existing destination files. Actual USB transfer acceptance requires a connected Android phone.
