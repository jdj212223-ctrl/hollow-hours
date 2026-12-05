# Hollow Hours figures (3D printing)

Every character, built from the same shapes as the game's 3D view (`src/view3d.rs`), about 65 to 78 mm tall,
on a round base. Two versions each:

- **normal** / **uncorrupted** (the Helix robots as they were before)
- **infected** / **corrupted**: head tilted to one side, arms reaching for you, bigger eyes

Make the STLs (46 figures, two files each):

```
pip install manifold3d trimesh numpy
python3 prints/make_figures.py            # writes prints/stl/
```

## Printing

- Each figure is `<name>-<version>-body.stl` (with two eye sockets) and `<name>-<version>-eyes.stl` (inlays that fill them).
- **Multi-material** (MMU3, XL, Core One with INDX): load both files at once, answer **Yes** to "load as a single
  object with multiple parts", give the eyes their own filament: black, or green for infected/corrupted.
- **One colour**: print only the body and paint the eye dimples.
- 0.2 mm layers, 15% infill. Supports **on build plate only** for the normal ones (under the halo);
  the infected/corrupted ones also need supports **everywhere** for the reaching arms.
- About 19 cm3 (about 24 g of PLA) each.

## Colours (closest filament)

| Character | Kind | Normal | Infected / corrupted |
|---|---|---|---|
| Ember | kind (antenna + halo) | `#D97852` | `#627B25` |
| Atlas | kind (antenna + halo) | `#BF8CF2` | `#56876D` |
| Verse | kind (antenna + halo) | `#66BFF2` | `#2EA66D` |
| Kigo | kind (antenna + halo) | `#8CE6B2` | `#3FBD50` |
| Clove | AI | `#D97852` | `#627B25` |
| Forge | AI | `#F2A633` | `#6D9617` |
| Palette | AI | `#E680CC` | `#67805C` |
| Spark | AI | `#59CCA6` | `#28AD4B` |
| Twin | AI | `#7399FF` | `#348F73` |
| Deepa | AI | `#5973F2` | `#28786D` |
| Volt | AI | `#73D933` | `#34B517` |
| Clerk-07 | Helix robot | `#BFBFC7` | `#56A65A` |
| Stocker-12 | Helix robot | `#A6B2B8` | `#4B9E53` |
| Cashier-3 | Helix robot | `#CCB899` | `#5CA145` |
| Gardener-2 | Helix robot | `#80B273` | `#399E34` |
| Lab-Unit-A1 | Helix robot | `#D9E0E6` | `#62BA67` |
| Lab-Unit-A2 | Helix robot | `#CCD6E0` | `#5CB465` |
| Lab-Unit-A3 | Helix robot | `#C7CCDB` | `#5AAD63` |
| Conductor | Helix robot | `#998CBF` | `#458756` |
| Night-Commuter | Helix robot | `#8C8073` | `#3F8034` |
| Courier-5 | Helix robot | `#B29E59` | `#509228` |
| Tower-Unit-T1 | Helix robot | `#B24C52` | `#506125` |
| Tower-Unit-T2 | Helix robot | `#A6474C` | `#4B5E22` |

Infected/corrupted eyes: `#66FF66` green. Normal eyes: black.
