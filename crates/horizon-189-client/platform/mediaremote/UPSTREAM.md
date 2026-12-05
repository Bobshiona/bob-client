MediaRemote Adapter by Jonas van den Berg and contributors.
BSD-3-Clause; see LICENSE.
Source: https://github.com/ungive/mediaremote-adapter
Commit: 9e9dcbe4f05e322a35e818c256b3e960c3a74f28

This macOS-only bridge supplies Now Playing artwork on current macOS.
It is built from source and embedded; users install nothing. All processing,
caching, timing and rendering stay in Rust. Apple system Perl hosts the
read-only stream, following upstream’s supported integration.
