# Bob Client: owner-approved UI direction

November 30 interview, superseding the earlier Apple/glass proposals.

## Approved

- Right Shift: a custom Bob identity, bold typography, asymmetric layout and restrained
  animation. Remove the frosted Apple-glass treatment; avoid generic glass cards and pills.
- Organization: search, categories and compact mod cards. Clicking a card opens its settings.
- Launcher: preserve its recognizable identity, but make it more playful and distinctive.
  Fix boot/launcher formatting, spacing, clipping and hierarchy as part of that work.
- ESC: preserve vanilla Minecraft menus and their normal controls. Audit the complete
  options tree, Controls, display/window-size options and Resource Packs. Do not silently
  omit normal controls or label an unimplemented option as functional.
- Resource Packs must be reachable and functional; retain the existing pack selection and
  ordering work rather than replacing it with a cosmetic screen.
- Interview and show concrete alternatives before committing to the remaining visual choices.

## Additional approved choices

- Palette: charcoal, burnt orange and cream.
- Two presets: Competitive and expressive Bob. Mod configuration remains shared; the
  presentation changes without silently enabling/disabling gameplay settings.
- Keep unsupported vanilla controls in their standard positions and visibly disabled
  until implemented. Full functional coverage remains the goal.
- A standalone interactive concept is saved in the private November 30 validation directory.
  It supports preset switching, search/categories, card/settings selection and boot preview.
  It is a review artifact, not a shipped browser/WebView UI.

## Execution order

1. Diagnose the reported Minemen failure, "Invalid native terrain frame".
2. Complete vanilla ESC/options coverage audit and resource-pack access.
3. Present the chosen Bob design as concrete mod-menu/launcher alternatives for review.
4. Implement the approved design with keyboard, scaling, scrolling, text-clipping and state
   persistence checks, followed by the full rendering/performance gate.

Do not take over the owner's mouse or screen while they are using the laptop. No new
launcher/mod-menu visuals have been shipped by this interview alone.
