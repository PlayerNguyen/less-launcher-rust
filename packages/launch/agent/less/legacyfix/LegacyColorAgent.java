package less.legacyfix;

import net.minecraft.launchwrapper.IClassTransformer;

/** LaunchWrapper class transformer that applies the legacy macOS color fix. */
public final class LegacyColorAgent implements IClassTransformer {
    private final LegacyColorTransformer delegate = new LegacyColorTransformer();

    @Override
    public byte[] transform(String name, String transformedName, byte[] bytes) {
        return delegate.transform(name, bytes);
    }
}
