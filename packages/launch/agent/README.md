# Legacy macOS color fix tweaker

Pre-1.6 Minecraft versions draw through LWJGL 2's `AWTGLCanvas`. On Apple Silicon macOS that
compositing path swaps the red and blue channels, so the launcher injects this LaunchWrapper
tweaker to switch affected games to LWJGL's native window and keep the display, cursor and
resize hooks in sync.

The compiled jar is embedded in the Rust binary from `assets/less-legacy-color-fix.jar`. To
rebuild it after changing the Java sources:

```sh
javac --release 8 \
  -cp <asm-all-4.1.jar>:<lwjgl-2.9.0.jar>:<launchwrapper-1.5.jar> \
  -d classes less/legacyfix/*.java
jar cf ../assets/less-legacy-color-fix.jar -C classes .
```
