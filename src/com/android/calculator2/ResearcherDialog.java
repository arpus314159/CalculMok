package com.android.calculator2;

import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.graphics.Color;
import android.graphics.Typeface;
import android.text.InputType;
import android.view.Gravity;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.EditText;
import android.widget.GridLayout;
import android.widget.HorizontalScrollView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;

public final class ResearcherDialog {
    private static final int[] PRECISIONS = {20, 35, 50, 100};
    private static final String[] SYMBOLS = {
        "π", "e", "φ", "τ",
        "√(", "∛(", "^", "!",
        "sin(", "cos(", "tan(", "ln(",
        "asin(", "acos(", "atan(", "log(",
        "sinh(", "cosh(", "tanh(", "log2(",
        "exp(", "abs(", "floor(", "ceil(",
        "gamma(", "mod(", "(", ")",
        "+", "-", "×", "÷"
    };

    private ResearcherDialog() {}

    public static void show(Context context) {
        final int[] selectedPrecision = {20};

        LinearLayout root = new LinearLayout(context);
        root.setOrientation(LinearLayout.VERTICAL);
        int pad = dp(context, 16);
        root.setPadding(pad, pad, pad, pad);

        TextView subtitle = new TextView(context);
        subtitle.setText("Presisi tinggi via rust_core (pilih digit belakang koma):");
        subtitle.setTextSize(13f);
        root.addView(subtitle);

        HorizontalScrollView precScroll = new HorizontalScrollView(context);
        LinearLayout precRow = new LinearLayout(context);
        precRow.setOrientation(LinearLayout.HORIZONTAL);
        precRow.setPadding(0, dp(context, 8), 0, dp(context, 8));
        Button[] precButtons = new Button[PRECISIONS.length];

        for (int i = 0; i < PRECISIONS.length; i++) {
            final int p = PRECISIONS[i];
            Button b = new Button(context);
            b.setText(p + " digit");
            b.setAllCaps(false);
            precButtons[i] = b;
            b.setOnClickListener(v -> {
                selectedPrecision[0] = p;
                for (int j = 0; j < precButtons.length; j++) {
                    precButtons[j].setAlpha(PRECISIONS[j] == p ? 1.0f : 0.55f);
                }
            });
            precRow.addView(b);
        }
        precButtons[0].setAlpha(1.0f);
        for (int j = 1; j < precButtons.length; j++) {
            precButtons[j].setAlpha(0.55f);
        }
        precScroll.addView(precRow);
        root.addView(precScroll);

        EditText input = new EditText(context);
        input.setHint("Contoh: sqrt(2) + pi^2");
        input.setText("pi");
        input.setTypeface(Typeface.MONOSPACE);
        input.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        root.addView(input);

        TextView resultView = new TextView(context);
        resultView.setTypeface(Typeface.MONOSPACE);
        resultView.setTextSize(14f);
        resultView.setTextIsSelectable(true);
        resultView.setPadding(dp(context, 8), dp(context, 10), dp(context, 8), dp(context, 10));
        resultView.setBackgroundColor(Color.parseColor("#18000000"));
        resultView.setText("Hasil akan muncul di sini...");
        root.addView(resultView);

        LinearLayout actionRow = new LinearLayout(context);
        actionRow.setOrientation(LinearLayout.HORIZONTAL);
        actionRow.setGravity(Gravity.END);
        actionRow.setPadding(0, dp(context, 8), 0, dp(context, 8));

        Button clearBtn = new Button(context);
        clearBtn.setText("Hapus");
        clearBtn.setAllCaps(false);
        clearBtn.setOnClickListener(v -> input.setText(""));

        Button copyBtn = new Button(context);
        copyBtn.setText("Salin Hasil");
        copyBtn.setAllCaps(false);
        copyBtn.setOnClickListener(v -> {
            ClipboardManager cm = (ClipboardManager) context.getSystemService(Context.CLIPBOARD_SERVICE);
            if (cm != null) {
                cm.setPrimaryClip(ClipData.newPlainText("CalculMok", resultView.getText()));
                Toast.makeText(context, "Hasil disalin", Toast.LENGTH_SHORT).show();
            }
        });

        Button evalBtn = new Button(context);
        evalBtn.setText("Hitung");
        evalBtn.setAllCaps(false);
        evalBtn.setOnClickListener(v -> {
            String expr = input.getText().toString().trim();
            if (expr.isEmpty()) {
                resultView.setText("Masukkan ekspresi matematika.");
                return;
            }
            String out = RustCore.safeEvalHighPrecision(expr, selectedPrecision[0]);
            resultView.setText(out);
        });

        actionRow.addView(clearBtn);
        actionRow.addView(copyBtn);
        actionRow.addView(evalBtn);
        root.addView(actionRow);

        ScrollView gridScroll = new ScrollView(context);
        GridLayout grid = new GridLayout(context);
        grid.setColumnCount(4);
        grid.setLayoutParams(new ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT));

        for (String sym : SYMBOLS) {
            Button btn = new Button(context);
            btn.setText(sym);
            btn.setAllCaps(false);
            btn.setTextSize(13f);
            GridLayout.LayoutParams lp = new GridLayout.LayoutParams();
            lp.width = 0;
            lp.columnSpec = GridLayout.spec(GridLayout.UNDEFINED, 1f);
            btn.setLayoutParams(lp);
            btn.setOnClickListener(v -> {
                int start = Math.max(input.getSelectionStart(), 0);
                int end = Math.max(input.getSelectionEnd(), 0);
                input.getText().replace(Math.min(start, end), Math.max(start, end), sym);
            });
            grid.addView(btn);
        }
        gridScroll.addView(grid);
        root.addView(gridScroll);

        new AlertDialog.Builder(context)
                .setTitle("CalculMok — Mode Peneliti")
                .setView(root)
                .setPositiveButton("Tutup", null)
                .show();
    }

    private static int dp(Context context, int value) {
        return Math.round(value * context.getResources().getDisplayMetrics().density);
    }
}
