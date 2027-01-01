package org.openshelter.notifications;

import android.Manifest;
import android.app.Notification;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;

/** Posts the notification of an alarm of {@link Alarms}; a tap on it opens the game. */
public class NotificationReceiver extends BroadcastReceiver {
    @Override
    public void onReceive(Context context, Intent intent) {
        if (context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS)
                != PackageManager.PERMISSION_GRANTED) {
            return;
        }
        Notification.Builder builder = new Notification.Builder(context, Alarms.CHANNEL_ID)
                .setSmallIcon(R.drawable.ic_openshelter_notification)
                .setContentTitle(intent.getStringExtra(Alarms.EXTRA_TITLE))
                .setContentText(intent.getStringExtra(Alarms.EXTRA_TEXT))
                .setAutoCancel(true);
        Intent game = context.getPackageManager()
                .getLaunchIntentForPackage(context.getPackageName());
        if (game != null) {
            builder.setContentIntent(PendingIntent.getActivity(
                    context, 0, game, PendingIntent.FLAG_IMMUTABLE));
        }
        Alarms.notifications(context)
                .notify(intent.getIntExtra(Alarms.EXTRA_ID, 0), builder.build());
    }
}
