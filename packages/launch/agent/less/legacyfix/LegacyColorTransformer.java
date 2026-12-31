package less.legacyfix;

import java.nio.charset.StandardCharsets;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.FieldInsnNode;
import org.objectweb.asm.tree.InsnNode;
import org.objectweb.asm.tree.JumpInsnNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;
import org.objectweb.asm.tree.VarInsnNode;

/** Rewrites legacy LWJGL 2 display setup so Apple Silicon macOS uses a native window. */
final class LegacyColorTransformer {
    private static final String DISPLAY = "org/lwjgl/opengl/Display";
    private static final String MINECRAFT = "net.minecraft.client.Minecraft";

    public byte[] transform(String className, byte[] bytes) {
        if (className == null || bytes == null) {
            return bytes;
        }
        try {
            if (MINECRAFT.equals(className)) {
                return patchMinecraft(bytes);
            }
            if (referencesMouse(bytes)) {
                return patchMouseHelper(bytes);
            }
        } catch (Throwable error) {
            error.printStackTrace();
        }
        return bytes;
    }

    private byte[] patchMinecraft(byte[] bytes) {
        ClassNode node = read(bytes);
        boolean changed = replaceSetParentCalls(node);
        for (Object entry : node.methods) {
            MethodNode method = (MethodNode) entry;
            if ("main".equals(method.name)
                && "([Ljava/lang/String;)V".equals(method.desc)) {
                changed |= patchMainVisibility(method);
            }
            if (hasCall(method, DISPLAY, "isCloseRequested")) {
                changed |= patchGameLoop(method);
            }
        }
        return changed ? write(node) : bytes;
    }

    private boolean replaceSetParentCalls(ClassNode node) {
        boolean changed = false;
        for (Object entry : node.methods) {
            MethodNode method = (MethodNode) entry;
            for (AbstractInsnNode insn = method.instructions.getFirst();
                 insn != null; insn = insn.getNext()) {
                if (insn instanceof MethodInsnNode) {
                    MethodInsnNode call = (MethodInsnNode) insn;
                    if (DISPLAY.equals(call.owner)
                        && "setParent".equals(call.name)
                        && "(Ljava/awt/Canvas;)V".equals(call.desc)) {
                        method.instructions.set(call, new MethodInsnNode(
                            Opcodes.INVOKESTATIC,
                            "less/legacyfix/LegacyWindow",
                            "adopt",
                            "(Ljava/awt/Canvas;)V"
                        ));
                        changed = true;
                    }
                }
            }
        }
        return changed;
    }

    private boolean patchMainVisibility(MethodNode method) {
        AbstractInsnNode last = null;
        for (AbstractInsnNode insn = method.instructions.getFirst();
             insn != null; insn = insn.getNext()) {
            if (insn instanceof MethodInsnNode) {
                MethodInsnNode call = (MethodInsnNode) insn;
                if ("java/awt/Frame".equals(call.owner)
                    && "setVisible".equals(call.name)
                    && "(Z)V".equals(call.desc)
                    && last instanceof InsnNode
                    && last.getOpcode() == Opcodes.ICONST_1) {
                    method.instructions.set(last, new InsnNode(Opcodes.ICONST_0));
                    return true;
                }
            }
            if (insn.getOpcode() >= 0) {
                last = insn;
            }
        }
        return false;
    }

    private boolean patchGameLoop(MethodNode method) {
        boolean changed = false;
        AbstractInsnNode[] insns = method.instructions.toArray();
        for (int i = 0; i < insns.length; i++) {
            AbstractInsnNode insn = insns[i];
            if (!(insn instanceof MethodInsnNode)) {
                continue;
            }
            MethodInsnNode call = (MethodInsnNode) insn;
            if (DISPLAY.equals(call.owner) && "isCloseRequested".equals(call.name)) {
                AbstractInsnNode prev = previousOpcode(insns, i);
                if (prev instanceof JumpInsnNode
                    && prev.getOpcode() == Opcodes.IFNONNULL) {
                    method.instructions.set(prev, new InsnNode(Opcodes.POP));
                    changed = true;
                }
            } else if ("java/awt/Canvas".equals(call.owner)
                && ("getWidth".equals(call.name) || "getHeight".equals(call.name))
                && "()I".equals(call.desc)) {
                changed |= replaceSizeGetter(
                    method, insns, i, call, "Ljava/awt/Canvas;"
                );
            }
        }
        return changed;
    }

    private byte[] patchMouseHelper(byte[] bytes) {
        ClassNode node = read(bytes);
        boolean changed = false;
        for (Object entry : node.methods) {
            MethodNode method = (MethodNode) entry;
            if (!hasCall(method, "org/lwjgl/input/Mouse", "setCursorPosition")) {
                continue;
            }
            AbstractInsnNode[] insns = method.instructions.toArray();
            for (int i = 0; i < insns.length; i++) {
                AbstractInsnNode insn = insns[i];
                if (insn instanceof MethodInsnNode) {
                    MethodInsnNode call = (MethodInsnNode) insn;
                    if ("java/awt/Component".equals(call.owner)
                        && ("getWidth".equals(call.name) || "getHeight".equals(call.name))
                        && "()I".equals(call.desc)) {
                        changed |= replaceSizeGetter(
                            method, insns, i, call, "Ljava/awt/Component;"
                        );
                    }
                }
            }
        }
        return changed ? write(node) : bytes;
    }

    private boolean replaceSizeGetter(
        MethodNode method,
        AbstractInsnNode[] insns,
        int index,
        MethodInsnNode call,
        String fieldDesc
    ) {
        AbstractInsnNode fieldNode = previousOpcode(insns, index);
        if (!(fieldNode instanceof FieldInsnNode)
            || fieldNode.getOpcode() != Opcodes.GETFIELD
            || !fieldDesc.equals(((FieldInsnNode) fieldNode).desc)) {
            return false;
        }
        int fieldIndex = method.instructions.indexOf(fieldNode);
        if (fieldIndex < 1) {
            return false;
        }
        AbstractInsnNode loadNode = method.instructions.get(fieldIndex - 1);
        if (loadNode == null
            || loadNode.getOpcode() != Opcodes.ALOAD
            || ((VarInsnNode) loadNode).var != 0) {
            return false;
        }
        method.instructions.remove(loadNode);
        method.instructions.remove(fieldNode);
        method.instructions.set(call, new MethodInsnNode(
            Opcodes.INVOKESTATIC,
            DISPLAY,
            call.name,
            "()I"
        ));
        return true;
    }

    private boolean hasCall(MethodNode method, String owner, String name) {
        for (AbstractInsnNode insn = method.instructions.getFirst();
             insn != null; insn = insn.getNext()) {
            if (insn instanceof MethodInsnNode) {
                MethodInsnNode call = (MethodInsnNode) insn;
                if (owner.equals(call.owner) && name.equals(call.name)) {
                    return true;
                }
            }
        }
        return false;
    }

    private AbstractInsnNode previousOpcode(AbstractInsnNode[] insns, int index) {
        for (int i = index - 1; i >= 0; i--) {
            if (insns[i].getOpcode() >= 0) {
                return insns[i];
            }
        }
        return null;
    }

    private boolean referencesMouse(byte[] bytes) {
        return new String(bytes, StandardCharsets.ISO_8859_1)
            .contains("org/lwjgl/input/Mouse");
    }

    private ClassNode read(byte[] bytes) {
        ClassNode node = new ClassNode();
        new ClassReader(bytes).accept(node, 0);
        return node;
    }

    private byte[] write(ClassNode node) {
        ClassWriter writer = new ClassWriter(0);
        node.accept(writer);
        return writer.toByteArray();
    }
}
