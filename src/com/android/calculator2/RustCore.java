package com.android.calculator2;

public final class RustCore {
    public static final boolean IS_LOADED;

    static {
        boolean loaded = false;
        try {
            System.loadLibrary("rust_core");
            loaded = true;
        } catch (Throwable ignored) {
        }
        IS_LOADED = loaded;
    }

    private RustCore() {}

    public static native String evalHighPrecision(String expr, int precision);

    public static String safeEvalHighPrecision(String expr, int precision) {
        if (!IS_LOADED) {
            return "Error: librust_core.so belum dimuat";
        }
        try {
            return evalHighPrecision(expr, precision);
        } catch (Throwable t) {
            return "Error: " + t.getMessage();
        }
    }
}
