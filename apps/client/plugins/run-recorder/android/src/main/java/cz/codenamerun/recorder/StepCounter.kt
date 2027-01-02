package cz.codenamerun.recorder

import android.content.Context
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import android.os.SystemClock

class StepCounter(context: Context) : SensorEventListener {
    private val manager = context.getSystemService(Context.SENSOR_SERVICE) as SensorManager
    private val detector: Sensor? = manager.getDefaultSensor(Sensor.TYPE_STEP_DETECTOR)
    private val stepTimesMs = ArrayDeque<Long>()
    private var startedAtMs = 0L
    private var isCounting = false

    @Synchronized
    fun start() {
        stepTimesMs.clear()
        startedAtMs = SystemClock.elapsedRealtime()
        isCounting = detector != null &&
            manager.registerListener(this, detector, SensorManager.SENSOR_DELAY_NORMAL)
    }

    @Synchronized
    fun stop() {
        manager.unregisterListener(this)
        isCounting = false
    }

    @Synchronized
    fun stepsPerMinute(): Double? {
        val nowMs = SystemClock.elapsedRealtime()
        if (!isCounting || nowMs - startedAtMs < WINDOW_MS) return null
        while (stepTimesMs.isNotEmpty() && stepTimesMs.first() < nowMs - WINDOW_MS) {
            stepTimesMs.removeFirst()
        }
        return stepTimesMs.size * (MINUTE_MS / WINDOW_MS.toDouble())
    }

    @Synchronized
    override fun onSensorChanged(event: SensorEvent) {
        stepTimesMs.addLast(event.timestamp / NANOS_PER_MILLI)
    }

    override fun onAccuracyChanged(sensor: Sensor, accuracy: Int) = Unit

    companion object {
        private const val WINDOW_MS = 20_000L
        private const val MINUTE_MS = 60_000L
        private const val NANOS_PER_MILLI = 1_000_000L
    }
}
