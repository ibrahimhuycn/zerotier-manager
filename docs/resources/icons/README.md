# ZeroTier brand icons

Source assets for the application icon, as supplied (unmodified zips):

| Zip | Contents |
|---|---|
| `ZeroTier-Icon-Gold.zip` | Full-colour mark, light-background variant — **the one in use** |
| `ZeroTier-Icon-dark.zip` | One-colour black mark for light backgrounds |
| `ZeroTier-Icon-white.zip` | One-colour white mark for dark backgrounds |
| `ZeroTier-Quantum-Branded-Icon.zip` | "Quantum" gradient-branded variant — **used by the Android app** |

Each zip carries `.svg` plus 1x/2x/4x PNGs.

## What ships

`data/io.github.ibrahim.ZerotierManager.svg` is the Gold SVG, normalised from a
180×176 canvas to 180×180 (content translated by 2px) so every raster size stays
undistorted. `data/icons/{48,64,128,256,512}.png` are rasterised from it, and
`install.sh` puts them into the standard hicolor theme directories.

Android uses the **Quantum** mark instead, so the sideloaded APK is never mistaken
for ZeroTier's own mobile app: `android/app/src/main/res/mipmap-*/ic_launcher.png`,
rasterised at 48/72/96/144/192 px.

Swapping variants is a one-file change: replace `data/io.github.ibrahim.ZerotierManager.svg`
and re-rasterise.

## Trademark

ZeroTier and the ZeroTier logo are trademarks of ZeroTier, Inc. This project is
not affiliated with, endorsed by, or supported by ZeroTier, Inc. Check ZeroTier's
brand guidelines before distributing builds.
