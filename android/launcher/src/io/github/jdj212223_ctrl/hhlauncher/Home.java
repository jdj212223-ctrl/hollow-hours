package io.github.jdj212223_ctrl.hhlauncher;

import android.app.Activity;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.content.pm.ResolveInfo;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.ColorMatrix;
import android.graphics.ColorMatrixColorFilter;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.drawable.Drawable;
import android.os.Bundle;
import android.view.MotionEvent;
import android.view.View;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/** HH Launcher: every app drawn as a Hollow Hours tile (dark glass, an aqua rim, the icon drained to the house's
 *  colours, a little ghost in the corner), on the night with the moon. Tap to open. Drag to scroll. */
public class Home extends Activity {
    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        setContentView(new Grid(this));
    }
    @Override protected void onResume() { super.onResume(); getWindow().getDecorView().invalidate(); }
    @Override public void onBackPressed() { /* a home screen stays */ }

    static class App { String label; Drawable icon; ComponentName cn; }

    static class Grid extends View {
        final List<App> apps = new ArrayList<>();
        final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG);
        final Paint drained = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
        float scroll = 0, downY = 0, lastY = 0; boolean dragged = false;

        Grid(Context c) {
            super(c);
            ColorMatrix m = new ColorMatrix(); m.setSaturation(0.25f);
            ColorMatrix tint = new ColorMatrix(new float[]{ 0.8f,0,0,0,0, 0,0.95f,0,0,10, 0,0,1.05f,0,25, 0,0,0,1,0 });
            m.postConcat(tint);
            drained.setColorFilter(new ColorMatrixColorFilter(m));
            load();
        }

        void load() {
            apps.clear();
            PackageManager pm = getContext().getPackageManager();
            Intent i = new Intent(Intent.ACTION_MAIN); i.addCategory(Intent.CATEGORY_LAUNCHER);
            for (ResolveInfo r : pm.queryIntentActivities(i, 0)) {
                if (r.activityInfo.packageName.equals(getContext().getPackageName())) continue;
                App a = new App();
                a.label = r.loadLabel(pm).toString();
                a.icon = r.loadIcon(pm);
                a.cn = new ComponentName(r.activityInfo.packageName, r.activityInfo.name);
                apps.add(a);
            }
            Collections.sort(apps, (x, y) -> x.label.compareToIgnoreCase(y.label));
        }

        float cell() { return getWidth() / 4f; }

        @Override protected void onDraw(Canvas c) {
            int w = getWidth(), h = getHeight();
            p.setShader(new LinearGradient(0, 0, 0, h, Color.rgb(4, 16, 34), Color.rgb(6, 46, 60), Shader.TileMode.CLAMP));
            c.drawRect(0, 0, w, h, p);
            p.setShader(null);
            // The moon.
            p.setColor(Color.argb(40, 200, 225, 255)); c.drawCircle(w * 0.8f, h * 0.1f, w * 0.12f, p);
            p.setColor(Color.rgb(226, 236, 248)); c.drawCircle(w * 0.8f, h * 0.1f, w * 0.06f, p);
            p.setColor(Color.rgb(120, 145, 175)); c.drawCircle(w * 0.82f, h * 0.095f, w * 0.052f, p);
            float cs = cell(), top = h * 0.2f - scroll;
            p.setTextAlign(Paint.Align.CENTER);
            p.setTextSize(cs * 0.13f);
            for (int k = 0; k < apps.size(); k++) {
                App a = apps.get(k);
                float x = (k % 4) * cs, y = top + (k / 4) * cs * 1.18f;
                if (y > h || y + cs < 0) continue;
                RectF tile = new RectF(x + cs * 0.14f, y + cs * 0.08f, x + cs * 0.86f, y + cs * 0.8f);
                float r = cs * 0.16f;
                p.setStyle(Paint.Style.FILL); p.setColor(Color.argb(215, 10, 28, 46)); c.drawRoundRect(tile, r, r, p);
                p.setColor(Color.argb(40, 255, 255, 255));
                c.drawRoundRect(new RectF(tile.left, tile.top, tile.right, tile.centerY()), r, r, p);
                p.setStyle(Paint.Style.STROKE); p.setStrokeWidth(cs * 0.015f); p.setColor(Color.rgb(92, 214, 255)); c.drawRoundRect(tile, r, r, p);
                p.setStyle(Paint.Style.FILL);
                Bitmap bm = Bitmap.createBitmap((int) (cs * 0.44f), (int) (cs * 0.44f), Bitmap.Config.ARGB_8888);
                Canvas bc = new Canvas(bm); a.icon.setBounds(0, 0, bm.getWidth(), bm.getHeight()); a.icon.draw(bc);
                c.drawBitmap(bm, tile.centerX() - bm.getWidth() / 2f, tile.centerY() - bm.getHeight() / 2f, drained);
                // The ghost, in the corner.
                float gx = tile.right - cs * 0.1f, gy = tile.top + cs * 0.1f, gr = cs * 0.055f;
                p.setColor(Color.WHITE); c.drawCircle(gx, gy, gr, p); c.drawRect(gx - gr, gy, gx + gr, gy + gr * 1.3f, p);
                p.setColor(Color.rgb(10, 20, 30)); c.drawCircle(gx - gr * 0.4f, gy, gr * 0.22f, p); c.drawCircle(gx + gr * 0.4f, gy, gr * 0.22f, p);
                p.setColor(Color.rgb(235, 242, 250));
                String l = a.label.length() > 12 ? a.label.substring(0, 11) + "." : a.label;
                c.drawText(l, x + cs / 2f, y + cs * 0.98f, p);
            }
            p.setTextSize(cs * 0.12f); p.setColor(Color.rgb(140, 170, 195));
            c.drawText("3:28", w / 2f, h * 0.08f, p);
        }

        @Override public boolean onTouchEvent(MotionEvent e) {
            switch (e.getAction()) {
                case MotionEvent.ACTION_DOWN: downY = lastY = e.getY(); dragged = false; return true;
                case MotionEvent.ACTION_MOVE:
                    if (Math.abs(e.getY() - downY) > 20) dragged = true;
                    scroll = Math.max(0, scroll - (e.getY() - lastY)); lastY = e.getY(); invalidate(); return true;
                case MotionEvent.ACTION_UP:
                    if (!dragged) {
                        float cs = cell(), top = getHeight() * 0.2f - scroll;
                        int col = (int) (e.getX() / cs), row = (int) ((e.getY() - top) / (cs * 1.18f));
                        int k = row * 4 + col;
                        if (e.getY() >= top && k >= 0 && k < apps.size()) {
                            Intent i = new Intent(Intent.ACTION_MAIN); i.addCategory(Intent.CATEGORY_LAUNCHER);
                            i.setComponent(apps.get(k).cn); i.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                            getContext().startActivity(i);
                        }
                    }
                    return true;
            }
            return super.onTouchEvent(e);
        }
    }
}
