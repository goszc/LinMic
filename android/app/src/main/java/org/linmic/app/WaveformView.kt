package org.linmic.app

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Shader
import android.util.AttributeSet
import android.util.TypedValue
import android.view.View
import kotlin.math.abs
import kotlin.math.min
import kotlin.math.sqrt

/** Smooth rounded bars with a vertical mint-to-teal gradient. */
class WaveformView @JvmOverloads constructor(context: Context, attrs: AttributeSet? = null, defStyleAttr: Int = 0) : View(context, attrs, defStyleAttr) {
    private val density = resources.displayMetrics.density
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE; strokeCap = Paint.Cap.ROUND }
    private val target = FloatArray(144)
    private val display = FloatArray(144)
    private val accent = themeColor(R.attr.accentColor, Color.rgb(94, 234, 212))
    private val accent2 = themeColor(R.attr.accentColor2, Color.rgb(45, 212, 191))
    private var visible = true
    private var lastFrame = 0L

    private fun themeColor(attr: Int, fallback: Int): Int {
        val tv = TypedValue()
        return if (context.theme.resolveAttribute(attr, tv, true)) tv.data else fallback
    }

    fun update(values: FloatArray) {
        val n = min(values.size, target.size)
        for (i in 0 until n) target[i] = values[i].coerceIn(0f, 1f)
        if (visible) postInvalidateOnAnimation()
    }

    override fun onWindowVisibilityChanged(visibility: Int) {
        super.onWindowVisibilityChanged(visibility)
        visible = visibility == VISIBLE
        if (visible) postInvalidateOnAnimation()
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        visible = true
        lastFrame = 0L
        postInvalidateOnAnimation()
    }

    override fun onDetachedFromWindow() {
        visible = false
        super.onDetachedFromWindow()
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val w = width.toFloat()
        val h = height.toFloat()
        if (w <= 0f || h <= 0f) return
        val now = System.nanoTime()
        val dt = if (lastFrame == 0L) 0.016f else ((now - lastFrame) / 1_000_000_000f).coerceIn(0f, 0.08f)
        lastFrame = now
        val k = (dt * 14f).coerceIn(0f, 1f)
        var moving = false
        for (i in display.indices) {
            val diff = target[i] - display[i]
            if (abs(diff) > 0.0005f) {
                display[i] += diff * k
                moving = true
            }
        }
        val bars = 32
        val gap = 4f * density
        val barW = ((w - gap * (bars - 1)) / bars).coerceIn(2f * density, 6f * density)
        val total = barW * bars + gap * (bars - 1)
        val x0 = (w - total) / 2f
        val mid = h / 2f
        paint.strokeWidth = barW
        paint.shader = LinearGradient(0f, 0f, 0f, h, accent, accent2, Shader.TileMode.CLAMP)
        for (i in 0 until bars) {
            var v = 0f
            for (j in 0 until 4) {
                val idx = 16 + i * 4 + j
                if (idx < display.size) v = maxOf(v, display[idx])
            }
            val amp = sqrt(v.coerceIn(0f, 1f))
            val half = 1.6f * density + amp * (h / 2f - 4f * density)
            val x = x0 + i * (barW + gap) + barW / 2f
            canvas.drawLine(x, mid - half, x, mid + half, paint)
        }
        paint.shader = null
        if (visible && moving) postInvalidateOnAnimation()
    }
}
