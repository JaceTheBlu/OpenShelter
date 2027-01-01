package org.openshelter.notifications;

import android.Manifest;
import android.app.Activity;
import android.content.pm.PackageManager;

import org.godotengine.godot.Godot;
import org.godotengine.godot.plugin.GodotPlugin;
import org.godotengine.godot.plugin.UsedByGodot;

/**
 * Local notifications of OpenShelter, reached from GDScript as the singleton
 * {@code OpenShelterNotifications} (godot/platform/notifications.gd). It holds no game rule:
 * it shows the given texts after the given delays. The method names are the ones GDScript
 * calls, hence their case.
 */
public class NotificationsPlugin extends GodotPlugin {
    private static final int PERMISSION_REQUEST = 4190;

    public NotificationsPlugin(Godot godot) {
        super(godot);
    }

    @Override
    public String getPluginName() {
        return "OpenShelterNotifications";
    }

    /** Shows a notification in {@code delaySeconds}; an existing {@code id} is replaced. */
    @UsedByGodot
    public void schedule(int id, int delaySeconds, String title, String text, String channel) {
        Activity activity = getActivity();
        if (activity != null) {
            Alarms.schedule(activity, id, delaySeconds, title, text, channel);
        }
    }

    /** Cancels the notification {@code id}, waiting or shown. */
    @UsedByGodot
    public void cancel(int id) {
        Activity activity = getActivity();
        if (activity != null) {
            Alarms.cancel(activity, id);
        }
    }

    /** Cancels every notification, waiting or shown. */
    @UsedByGodot
    public void cancel_all() {
        Activity activity = getActivity();
        if (activity != null) {
            Alarms.cancelAll(activity);
        }
    }

    /** {@code true} if the application may post notifications. */
    @UsedByGodot
    public boolean has_permission() {
        Activity activity = getActivity();
        return activity != null
                && activity.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS)
                        == PackageManager.PERMISSION_GRANTED;
    }

    /** Asks the system for the permission (Android 13 and later: the minimum SDK is 34). */
    @UsedByGodot
    public void request_permission() {
        Activity activity = getActivity();
        if (activity != null && !has_permission()) {
            activity.runOnUiThread(() -> activity.requestPermissions(
                    new String[] {Manifest.permission.POST_NOTIFICATIONS}, PERMISSION_REQUEST));
        }
    }
}
