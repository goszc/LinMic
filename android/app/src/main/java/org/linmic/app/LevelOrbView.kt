package org.linmic.app

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.RadialGradient
import android.graphics.RectF
import android.graphics.Shader
import android.util.AttributeSet
import android.util.TypedValue
import android.view.View
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.log10
import kotlin.math.min
import kotlin.math.sin
import kotlin.math.sqrt

/** Smooth animated circular level dial with gradient arc, ticks, rotating dashes and soft glow. */
class LevelOrbView @JvmOverloads constructor(context: Context, attrs: AttributeSet? = null, defStyleAttr: Int = 0) : View(context, attrs, defStyleAttr) {
    private val density = resources.displayMetrics.density
    private val fill = Paint(Paint.ANTI_ALIAS_FLAG)
    private val stroke = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE; strokeCap = Paint.Cap.ROUND }
    private val accent = themeColor(R.attr.accentColor, Color.rgb(94, 234, 212))
    private val accent2 = themeColor(R.attr.accentColor2, Color.rgb(45, 212, 191))
    private val sky = Color.rgb(125, 211, 252)
    private val warning = themeColor(R.attr.warningColor, Color.rgb(251, 191, 36))
    private val dim = themeColor(R.attr.secondaryColor, Color.rgb(143, 166, 162))
    private val hair = themeColor(android.R.attr.textColorPrimary, Color.WHITE)
    private var target = 0f
    private var display = 0f
    private var phase = 0f
    private var active = false
    private var muted = false
    private var visible = true
    private var lastFrame = 0L
    private val rect = RectF()

    private fun themeColor(attr: Int, fallback: Int): Int {
        val tv = TypedValue()
        return if (context.theme.resolveAttribute(attr, tv, true)) tv.data else fallback
    }

    private fun withAlpha(color: Int, alpha: Float): Int = Color.argb((alpha * 255f).toInt().coerceIn(0, 255), Color.red(color), Color.green(color), Color.blue(color))

    fun update(peak: Float, streaming: Boolean, isMuted: Boolean) {
        val db = 20f * log10(peak.coerceAtLeast(0.000001f))
        target = if (streaming) ((db + 60f) / 60f).coerceIn(0f, 1f) else 0f
        active = streaming
        muted = isMuted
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
        val moving = active || abs(target - display) > 0.004f
        if (active) phase = (phase + dt * 1.1f) % (2f * Math.PI.toFloat())
        if (moving || display > 0.002f) display += (target - display) * (dt * 9f).coerceIn(0f, 1f)
        val tone1: Int
        val tone2: Int
        when {
            muted -> { tone1 = warning; tone2 = warning }
            active -> { tone1 = accent; tone2 = sky }
            else -> { tone1 = dim; tone2 = dim }
        }
        val cx = w / 2f
        val cy = h / 2f
        val outer = min(w, h) / 2f - 4f * density
        val radius = outer - 14f * density
        if (active) {
            val pulse = 0.5f + 0.5f * sin(phase * 1.6f)
            fill.shader = RadialGradient(cx, cy, outer + 6f * density,
                intArrayOf(withAlpha(tone1, 0f), withAlpha(tone1, 0.05f + 0.04f * pulse), withAlpha(tone1, 0f)),
                floatArrayOf(0f, 0.72f, 1f), Shader.TileMode.CLAMP)
            canvas.drawCircle(cx, cy, outer + 6f * density, fill)
            fill.shader = null
        }
        // Outer hairline ring and tick marks.
        stroke.shader = null
        stroke.strokeWidth = 1f * density
        stroke.color = withAlpha(hair, 0.07f)
        canvas.drawCircle(cx, cy, outer, stroke)
        for (tick in 0 until 60) {
            val angle = tick * Math.PI.toFloat() * 2f / 60f
            val major = tick % 5 == 0
            stroke.strokeWidth = 1.4f * density
            stroke.color = withAlpha(hair, if (major) 0.16f else 0.06f)
            val r0 = outer - if (major) 5.5f * density else 3.5f * density
            canvas.drawLine(cx + cos(angle) * r0, cy + sin(angle) * r0, cx + cos(angle) * outer, cy + sin(angle) * outer, stroke)
        }
        val start = 135f
        val sweep = 270f
        rect.set(cx - radius, cy - radius, cx + radius, cy + radius)
        stroke.color = withAlpha(hair, 0.08f)
        stroke.strokeWidth = 8f * density
        canvas.drawArc(rect, start, sweep, false, stroke)
        val clamped = display.coerceIn(0f, 1f)
        if (clamped > 0.015f) {
            stroke.shader = LinearGradient(cx - radius, cy - radius, cx + radius, cy + radius, tone1, tone2, Shader.TileMode.CLAMP)
            stroke.strokeWidth = 20f * density
            stroke.alpha = 56
            canvas.drawArc(rect, start, sweep * clamped, false, stroke)
            stroke.alpha = 255
            stroke.strokeWidth = 8f * density
            canvas.drawArc(rect, start, sweep * clamped, false, stroke)
            stroke.shader = null
        }
        if (active) {
            stroke.shader = null
            stroke.color = withAlpha(tone1, 0.5f)
            stroke.strokeWidth = 2.4f * density
            val dash = Math.PI.toFloat() * 2f / 3f
            for (k in 0 until 3) {
                val a = phase + k * dash
                val deg = Math.toDegrees(a.toDouble()).toFloat()
                canvas.drawArc(rect, deg, 26f, false, stroke)
            }
        }
        val discR = radius - 8f * density
        fill.shader = RadialGradient(cx - outer * 0.28f, cy - outer * 0.32f, discR,
            intArrayOf(withAlpha(hair, 0.085f), withAlpha(hair, 0.03f), withAlpha(Color.BLACK, 0.06f)),
            floatArrayOf(0f, 0.55f, 1f), Shader.TileMode.CLAMP)
        canvas.drawCircle(cx, cy, discR, fill)
        fill.shader = null
        stroke.color = withAlpha(hair, 0.06f)
        stroke.strokeWidth = 1f * density
        canvas.drawCircle(cx, cy, discR, stroke)
        if (visible && (moving || display > 0.002f)) postInvalidateOnAnimation()
    }
}
