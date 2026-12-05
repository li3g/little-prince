# Assets

The game ships the models from `assets/` and the fallback fonts embedded by [rayui v0.4.1](https://github.com/gizlet/rayui/tree/v0.4.1/fonts). Gizlet Sans is supplied by the Runtime through `GIZLET_FONT_DIR`. Everything else on screen, the planets, plants, biplane, birds, troubles,
particles, shaders and sound effects, is made in code at start-up. Each package carries this file and the licenses
below in `licenses/`.

| File | Name | Author | Source | License | Version or date |
| --- | --- | --- | --- | --- | --- |
| `assets/hero/little-prince.glb` | The Little Prince | This project | [`models/little-prince`](models/little-prince), exported by `scripts/export-hero.py` | [CC0 1.0](assets/hero/LICENSE.txt) | In this repository |
| `assets/npc/fox.glb` | Fox | Quaternius | [Poly Pizza](https://poly.pizza/m/Bc97C66HKi) | [CC0 1.0](assets/npc/LICENSE.txt) | Added 2026-11-28; converted by `scripts/npc.py` |
| `assets/npc/lamplighter.glb` | Worker, recoloured as the lamplighter | Quaternius | [Poly Pizza](https://poly.pizza/m/Yg2bQZO6Hj) | [CC0 1.0](assets/npc/LICENSE.txt) | Added 2026-11-28; converted by `scripts/npc.py` |
| `rayui/fonts/Inter-{Regular,SemiBold}.ttf` | Inter | The Inter Project Authors | [rsms/inter](https://github.com/rsms/inter) | [SIL OFL 1.1](assets/fonts/Inter-OFL.txt) | rayui v0.4.1 |
| `rayui/fonts/SpaceGrotesk-Bold.ttf` | Space Grotesk Bold | The Space Grotesk Project Authors | [floriankarsten/space-grotesk](https://github.com/floriankarsten/space-grotesk) | [SIL OFL 1.1](assets/fonts/SpaceGrotesk-OFL.txt) | rayui v0.4.1 |
| `rayui/fonts/DroidSansFallbackFull.ttf` | Droid Sans Fallback | Google, Android Open Source Project | [Android Open Source Project](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/data/fonts/) | [Apache 2.0](assets/fonts/DroidSansFallback-LICENSE.txt) | rayui v0.4.1 |

The shared renderer rayui and gizlet-device-input use the same [MIT notice](LICENSE) as the game. rayui's font parser uses [ttf-parser's MIT notice](assets/fonts/ttf-parser-MIT.txt).

The story follows Antoine de Saint-Exupéry's *Le Petit Prince* (1943), which is in the public domain in most countries
but not everywhere; "Le Petit Prince" is a registered trademark. See the README's credits.
