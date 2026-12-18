package org.linmic.app

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RadialGradient
import android.graphics.Shader
import android.util.AttributeSet
import android.util.TypedValue
import android.view.View
import kotlin.random.Random

/** Static, lightweight textured backdrop: dark base, soft aurora glows and fine grain dots. */
class BackdropView @JvmOverloads constructor(context: Context, attrs: AttributeSet? = null, defStyleAttr: Int = 0) : View(context, attrs, defStyleAttr) {
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val density = resources.displayMetrics.density
    private val accent = themeColor(R.attr.glowColor, Color.rgb(94, 234, 212))
    private val violet = themeColor(R.attr.violetColor, Color.rgb(167, 139, 250))
    private val bg = themeColor(R.attr.bgColor, Color.rgb(7, 11, 16))
    private val grain = themeColor(android.R.attr.textColorPrimary, Color.WHITE)

    private fun themeColor(attr: Int, fallback: Int): Int {
        val tv = TypedValue()
        return if (context.theme.resolveAttribute(attr, tv, true)) tv.data else fallback
    }

    private fun withAlpha(color: Int, alpha: Float): Int = Color.argb((alpha * 255f).toInt().coerceIn(0, 255), Color.red(color), Color.green(color), Color.blue(color))

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val w = width.toFloat()
        val h = height.toFloat()
        if (w <= 0f || h <= 0f) return
        canvas.drawColor(bg)
        var radius = w * 0.85f
        paint.shader = RadialGradient(
            w * 0.18f, h * 0.06f, radius,
            intArrayOf(withAlpha(accent, 0.16f), withAlpha(accent, 0.05f), withAlpha(accent, 0f)),
            floatArrayOf(0f, 0.45f, 1f), Shader.TileMode.CLAMP
        )
        canvas.drawRect(0f, 0f, w, h, paint)
        radius = w * 0.9f
        paint.shader = RadialGradient(
            w * 0.94f, h * 0.94f, radius,
            intArrayOf(withAlpha(violet, 0.14f), withAlpha(violet, 0.04f), withAlpha(violet, 0f)),
            floatArrayOf(0f, 0.5f, 1f), Shader.TileMode.CLAMP
        )
        canvas.drawRect(0f, 0f, w, h, paint)
        paint.shader = null
        val step = 22f * density
        val random = Random(0x5EED)
        paint.color = withAlpha(grain, 0.045f)
        var y = step * 0.5f
        while (y < h) {
            var x = step * 0.5f
            while (x < w) {
                val ox = (random.nextFloat() - 0.5f) * step * 0.8f
                val oy = (random.nextFloat() - 0.5f) * step * 0.8f
                canvas.drawCircle(x + ox, y + oy, (0.5f + random.nextFloat() * 0.5f) * density, paint)
                x += step
            }
            y += step
        }
    }
}
