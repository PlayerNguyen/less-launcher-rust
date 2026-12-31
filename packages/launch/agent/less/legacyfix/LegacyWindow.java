package less.legacyfix;

import java.awt.Canvas;
import java.awt.Component;
import java.awt.Frame;

/** Runtime bridge that gives legacy LWJGL 2 games a native window instead of an AWT canvas. */
public final class LegacyWindow {
    private LegacyWindow() {}

    public static void adopt(Canvas canvas) {
        if (canvas == null) {
            return;
        }
        int width = canvas.getWidth();
        int height = canvas.getHeight();
        if (width <= 0 || height <= 0) {
            width = 854;
            height = 480;
        }
        Component current = canvas;
        while (current != null && !(current instanceof Frame)) {
            current = current.getParent();
        }
        if (current != null) {
            ((Frame) current).setVisible(false);
        }
        org.lwjgl.opengl.Display.setResizable(true);
        try {
            org.lwjgl.opengl.Display.setDisplayMode(
                new org.lwjgl.opengl.DisplayMode(width, height)
            );
        } catch (org.lwjgl.LWJGLException error) {
            error.printStackTrace();
        }
    }
}
