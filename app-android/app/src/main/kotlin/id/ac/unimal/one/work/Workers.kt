package id.ac.unimal.one.work

import android.content.Context
import androidx.work.Constraints
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.ExistingWorkPolicy
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import id.ac.unimal.one.UnimalApp
import id.ac.unimal.one.core.Formatters
import id.ac.unimal.one.core.SchedulePayloads
import id.ac.unimal.one.core.StateStore
import id.ac.unimal.one.core.UnimalGateway
import id.ac.unimal.one.platform.NotificationHelper
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.withTimeoutOrNull
import java.util.concurrent.TimeUnit

/** Nama pekerjaan yang dijadwalkan. */
object WorkScheduler {
    private const val REMINDER_PERIODIC = "class-reminder-periodic"
    private const val RAMA_SYNC_ONETIME = "rama-sync-onetime"

    /** Pengingat kelas periodik 15 menit (minimum WorkManager). */
    fun enqueueClassReminders(context: Context) {
        val request = PeriodicWorkRequestBuilder<ClassReminderWorker>(15, TimeUnit.MINUTES)
            .setConstraints(
                Constraints.Builder()
                    .setRequiredNetworkType(NetworkType.NOT_REQUIRED)
                    .build(),
            )
            .build()
        WorkManager.getInstance(context).enqueueUniquePeriodicWork(
            REMINDER_PERIODIC,
            ExistingPeriodicWorkPolicy.UPDATE,
            request,
        )
    }

    fun cancelClassReminders(context: Context) {
        WorkManager.getInstance(context).cancelUniqueWork(REMINDER_PERIODIC)
    }

    /** Sinkronisasi RAMA sekali jalan; Wi-Fi only dihormati dari StateStore. */
    fun enqueueRamaSync(context: Context, wifiOnly: Boolean) {
        val constraints = Constraints.Builder()
            .setRequiredNetworkType(if (wifiOnly) NetworkType.UNMETERED else NetworkType.CONNECTED)
            .build()
        val request = OneTimeWorkRequestBuilder<RamaSyncWorker>()
            .setConstraints(constraints)
            .build()
        WorkManager.getInstance(context).enqueueUniqueWork(
            RAMA_SYNC_ONETIME,
            ExistingWorkPolicy.KEEP,
            request,
        )
    }
}

private suspend fun gatewayFromApplication(context: Context): UnimalGateway? {
    val app = context.applicationContext as? UnimalApp ?: return null
    return withTimeoutOrNull(15_000) {
        app.gatewayState.first { it != null }
    }?.also { /* gateway siap */ } ?: app.gatewayState.value
}

/**
 * Memeriksa kelas berikutnya dari snapshot Portal; memberi notifikasi bila
 * sudah dalam jendela pengingat (`reminderMinutes` dari StateStore).
 * Tanpa jaringan dan tanpa membuka engine kedua (memakai gateway proses).
 */
class ClassReminderWorker(
    appContext: Context,
    params: WorkerParameters,
) : CoroutineWorker(appContext, params) {

    override suspend fun doWork(): Result {
        val store = StateStore(applicationContext)
        if (!store.reminderEnabled) return Result.success()
        val gateway = gatewayFromApplication(applicationContext) ?: return Result.retry()
        val snapshots = runCatching { gateway.snapshots() }.getOrDefault(emptyList())
        val entries = SchedulePayloads.schedules(snapshots)
        if (entries.isEmpty()) return Result.success()
        val reminders = runCatching {
            gateway.reminders(entries, store.reminderMinutes)
        }.getOrDefault(emptyList())
        val now = System.currentTimeMillis()
        val upcoming = reminders.firstOrNull { it.fireAtUtcMs >= now - 60_000 } ?: return Result.success()
        val entry = upcoming.scheduleClass
        NotificationHelper.notifyClassReminder(
            applicationContext,
            entry.courseName,
            "${entry.day} ${Formatters.formatMinutes(entry.startMinute)}" +
                (entry.room?.let { " • $it" } ?: ""),
        )
        return Result.success()
    }
}

/** Sinkronisasi incremental RAMA latar (memakai gateway proses yang sama). */
class RamaSyncWorker(
    appContext: Context,
    params: WorkerParameters,
) : CoroutineWorker(appContext, params) {

    override suspend fun doWork(): Result {
        val gateway = gatewayFromApplication(applicationContext) ?: return Result.retry()
        return runCatching {
            gateway.startSync("incremental")
            Result.success()
        }.getOrElse { Result.retry() }
    }
}
