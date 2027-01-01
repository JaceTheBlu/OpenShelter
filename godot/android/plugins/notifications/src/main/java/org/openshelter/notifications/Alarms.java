package org.openshelter.notifications;

import android.app.AlarmManager;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.Manifest;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.SystemClock;

import java.util.HashSet;
import java.util.Set;

/**
 * The waiting notifications: one inexact alarm each (no exact-alarm permission). Their
 * identifiers are kept in the preferences, so that a later run of the game can cancel them.
 * A restart of the device drops the alarms.
 */
final class Alarms {
    static final String CHANNEL_ID = "openshelter";
    static final String EXTRA_ID = "id";
    static final String EXTRA_TITLE = "title";
    static final String EXTRA_TEXT = "text";
    private static final String PREFERENCES = "openshelter_notifications";
    private static final String PENDING = "pending";

    private Alarms() {}

    static void schedule(
            Context context, int id, int delaySeconds, String title, String text, String channel) {
        notifications(context).createNotificationChannel(new NotificationChannel(
                CHANNEL_ID, channel, NotificationManager.IMPORTANCE_DEFAULT));
        Intent intent = intent(context)
                .putExtra(EXTRA_ID, id)
                .putExtra(EXTRA_TITLE, title)
                .putExtra(EXTRA_TEXT, text);
        PendingIntent alarm = PendingIntent.getBroadcast(
                context, id, intent,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        long at = SystemClock.elapsedRealtime() + Math.max(delaySeconds, 0) * 1000L;
        alarms(context).setAndAllowWhileIdle(AlarmManager.ELAPSED_REALTIME_WAKEUP, at, alarm);
        Set<String> ids = pending(context);
        ids.add(Integer.toString(id));
        keep(context, ids);
    }

    static void cancel(Context context, int id) {
        drop(context, id);
        notifications(context).cancel(id);
        Set<String> ids = pending(context);
        ids.remove(Integer.toString(id));
        keep(context, ids);
    }

    static void cancelAll(Context context) {
        for (String id : pending(context)) {
            drop(context, Integer.parseInt(id));
        }
        notifications(context).cancelAll();
        keep(context, new HashSet<>());
    }

    private static void drop(Context context, int id) {
        PendingIntent alarm = PendingIntent.getBroadcast(
                context, id, intent(context),
                PendingIntent.FLAG_NO_CREATE | PendingIntent.FLAG_IMMUTABLE);
        if (alarm != null) {
            alarms(context).cancel(alarm);
            alarm.cancel();
        }
    }

    private static Intent intent(Context context) {
        return new Intent(context, NotificationReceiver.class);
    }

    private static AlarmManager alarms(Context context) {
        return context.getSystemService(AlarmManager.class);
    }

    static NotificationManager notifications(Context context) {
        return context.getSystemService(NotificationManager.class);
    }

    private static SharedPreferences preferences(Context context) {
        return context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE);
    }

    /** A copy: the set returned by the preferences must not be changed. */
    private static Set<String> pending(Context context) {
        return new HashSet<>(preferences(context).getStringSet(PENDING, new HashSet<>()));
    }

    private static void keep(Context context, Set<String> ids) {
        preferences(context).edit().putStringSet(PENDING, ids).apply();
    }

    /**
     * {@code true} if the application may post notifications: the runtime permission from
     * Android 13, the notification setting of the application before.
     */
    static boolean canPost(Context context) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            return context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS)
                    == PackageManager.PERMISSION_GRANTED;
        }
        return notifications(context).areNotificationsEnabled();
    }
}
