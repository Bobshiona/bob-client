# Bob native UI: research and revised direction

The first browser concept was rejected by the owner. It is not an approved specification.
The launcher is already Rust (`crates/horizon-189-client/src/launcher.rs`), sharing the
native Canvas/Metal renderer with the client. No HTML, JS or WebView is a shipping UI target.

## Sources and what they establish

- [Badlion's official mod guide](https://www.badlion.net/minecraft-blog/minecraft-mods)
  documents name search, category filters, separate toggles/settings, favorites, and an
  in-world HUD editor with position/scale customization. These are documented workflows,
  not evidence of a measured popularity ranking.
- [Lunar's mod-menu update](https://www.lunarclient.com/news/lunar-client-monthly-recap-july-2026)
  documents favorites pinned above the remaining mods.
- [Lunar's starting guide](https://www.lunarclient.com/news/getting-started-with-lunar-client)
  documents Right Shift entry, configurable mods and launcher-to-game access.
- [Community discussion](https://www.reddit.com/r/CompetitiveMinecraft/comments/1g5etmz/)
  includes requests to reposition vanilla HUD elements. Treat this as qualitative feedback,
  not a representative survey.

Use those interaction patterns with original Bob assets and native implementations. The
project's never-build list remains in force; other clients' feature lists do not override it.

## Applied skill sources

- [Anti-AI-Slop](https://github.com/Krirox/anti-ai-slop-skills/blob/main/SKILL.md)
- [Antialgorithm](https://github.com/mankidev/antialgorithm/blob/main/SKILL.md), including
  its interface-specific guidance in visuals.md.

The local design-taste skill was also consulted. Where a general rule conflicts with the
owner's fixed palette or native stack, the owner's choices win. No unreviewed downloaded
scripts were executed or installed globally.

## Why the rejected concept failed

Source-based anti-slop audit: 20/30, not a screenshot-verified score. The strongest problems
were oversized promotional headlines, arbitrary numbered cards, and a generic sidebar/grid
that could describe any settings dashboard. The expressive preset mostly changed decoration;
the mock did not model a real player's complete mod-setting workflow.

Remove the slogans, decorative sequence numbers, gradient wedge and invented demo telemetry.
Changing orange shades is not a redesign. Search results, favorites, selected settings and
the player's actual HUD must determine the layout.

## Chosen direction: configure the match on the match

The in-world HUD canvas is the main work area. A compact inventory-like mod drawer owns
search, category filters and favorite cards. Selecting a HUD mod selects its actual on-screen
widget; its settings appear beside the canvas. Keep the selected widget and its placement
visible while editing. Non-HUD mods open their controls in the same settings area. The
existing HUD drag editor is the foundation, not a second unrelated editor.

Competitive uses a compact drawer, short labels and immediate state feedback. Expressive
Bob gives the player/arena presentation more space and uses a restrained equip/open motion.
Both share the same mod configuration, controls and geometry rules; a theme switch must not
silently change gameplay options. The owner chose charcoal, burnt orange and cream.

The launcher stays arena-first, with the selected real server and Play as the main action.
Account state, selected resource packs and update progress remain readable without marketing
copy or dashboard numbers. Preserve the existing native live arena and pixel-crisp identity.
Boot stages use measured progress when available and an honest stage label otherwise; no
invented percentages. Long server names, sign-in errors and update failures must fit.

Vanilla ESC/Options remain a separate visual language. Retain normal button positions and
show unsupported controls disabled until implemented. Resource Packs and window/display
options must be in the coverage audit.

## Native implementation status

The native Rust drawer now has persisted favorites, favorite-first category/search results,
separate quick actions and card settings, Back/Escape navigation, HUD scale controls and an
Edit HUD action. Selecting a left-side HUD widget moves its settings to the opposite side
and highlights the real widget. Both presentation presets share the same configuration;
Competitive uses a narrower drawer and denser state-first cards; Bob uses a wider drawer,
larger headings and descriptive cards. The distinction is deliberately
restrained, rather than two different sets of gameplay settings.

The remaining iOS-style mod switches/buttons and H monogram are removed. Native Canvas
primitives use the owner's warm palette. The live arena/pixel-font launcher remains Rust;
measured label fitting bounds Play, server names, account diagnostics and update text.
Errors wrap above the footer instead of running off the window. Original Bob framing uses
an orange selected-server edge and charcoal panels around the actual server/Play workflow.

Vanilla ESC is the default, including migration of old glass profiles. The Video Settings
slots were checked against the owned vanilla jar. Unsupported settings stay disabled;
small windows scroll, with a draggable scrollbar and fixed Done button. Window Size saves
logical dimensions and restores them after fullscreen. Packs opens the existing real pack
selector/reload path. Detailed coverage and remaining gaps are in 189-options-coverage.md.

The HTML mockup remains rejected and is not a shipping surface. Native captures, gates and
limitations for this pass are recorded in HANDOFF.md. The owner's desktop restriction was
lifted, but native mouse-driven inspection was unavailable because macOS was locked; no
unlock was attempted. Automated captures use isolated local fixtures and do not touch the
owner's saved settings.
