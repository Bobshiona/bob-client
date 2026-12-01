# Native 1.8.9 options coverage

November 30 owner pass. The standard ESC screens use Minecraft's widgets and layouts.
Old profiles selecting glass are migrated to vanilla. Right Shift is the separate Bob mod
menu; it does not replace ESC or change gameplay settings when a presentation preset changes.

## ESC and Options

Return to Game, Options and Disconnect work. Achievements, Statistics and Open to LAN remain
in their standard positions, disabled. Options retains FOV and server-owned Difficulty on
the top row; Difficulty is disabled. Skin Customization, Music & Sounds, Video Settings,
Controls, Chat Settings and Resource Packs open their existing working screens. Language,
Broadcast Settings and Snooper Settings remain disabled. Resource Packs supports enabled
stack ordering and applies the stack on Done; the mod menu also links to that same screen.

## Video Settings

The sixteen vanilla slots and their order were checked against `GuiVideoSettings` (`ayb`)
and `GameSettings.Options` in the owner's installed 1.8.9 jar; no bytecode or assets are
stored here. Smooth Lighting, 3D Anaglyph, Alternate Blocks and Use VBOs are visible but
disabled. VBOs are an OpenGL option; this client uses native Metal. The remaining vanilla
choices work within the renderer's documented limits, including Fast/OFF clouds and the
frame-cap based VSync policy. Render Scale and Window Size follow the vanilla slots.
Small GUI layouts scroll the list with the wheel or draggable scrollbar; Done stays outside
the scrolling content. VSync follows this client's cap policy: enabling selects display pacing,
and disabling selects Unlimited. An independent VSync-plus-FPS-cap combination is not exposed.

Window Size chooses logical window dimensions, independent of render scale and Retina
backing resolution. The chosen size is persisted; fullscreen retains it for return to a
window. Presets are 960×600, 1280×720, 1600×900 and 1920×1080. Manual window resizing remains
available through macOS; arbitrary resolutions are not exposed as a text-entry control.

## Remaining gaps

Disabled controls above are intentional, not completed implementations. Fancy volumetric
clouds, a Language screen, public statistics/achievements, LAN hosting and broadcast screens
remain absent. Do not describe this pass as full vanilla feature parity. Live Hypixel and
Minemen sessions remain the owner's manual validation gate; all automation stays on localhost.
