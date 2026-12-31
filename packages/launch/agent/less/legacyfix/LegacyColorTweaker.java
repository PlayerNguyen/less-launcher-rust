package less.legacyfix;

import net.minecraft.launchwrapper.LaunchClassLoader;
import net.minecraft.launchwrapper.VanillaTweaker;

/** LaunchWrapper tweaker that registers the legacy macOS color fix alongside vanilla tweaks. */
public final class LegacyColorTweaker extends VanillaTweaker {
    @Override
    public void injectIntoClassLoader(LaunchClassLoader classLoader) {
        super.injectIntoClassLoader(classLoader);
        classLoader.registerTransformer("less.legacyfix.LegacyColorAgent");
    }
}
