// Negative test for Blood 0.0.25. Run only under a private dbus-run-session.
#include "ui_linux.h"
#include <assert.h>
#include <stdio.h>
#include <dbus/dbus.h>
#if !UI_LINUX_HAS_ATSPI
#error "Install the Linux shell and dbus-1 development headers for this probe."
#endif

int main(void) {
    uint64_t caps = blood_ui_capabilities();
    assert((caps & UI_CAP_UI_SCALE) && !(caps & UI_CAP_A11Y));
    DBusConnection *watch = dbus_bus_get_private(DBUS_BUS_SESSION, NULL);
    assert(watch);
    DBusError error = DBUS_ERROR_INIT;
    dbus_bus_add_match(watch, "type='signal',interface='org.a11y.atspi.Event.Object'", &error);
    assert(!dbus_error_is_set(&error));
    UiLinuxA11y *adapter = ui_linux_a11y_create("Synthetic");
    assert(adapter && ui_linux_a11y_announce(adapter, (const uint8_t *)"test", 4, true));
    int seen = 0;
    for (int i = 0; i < 20 && !seen; i++) {
        dbus_connection_read_write(watch, 100);
        DBusMessage *msg;
        while ((msg = dbus_connection_pop_message(watch))) {
            if (dbus_message_is_signal(msg, "org.a11y.atspi.Event.Object", "Announcement")) {
                printf("CAP_A11Y=0, D-Bus headers found, session bus Announcement signature=%s\n",
                    dbus_message_get_signature(msg));
                assert(dbus_message_has_signature(msg, "sii"));
                seen++;
            }
            dbus_message_unref(msg);
        }
    }
    ui_linux_a11y_destroy(adapter);
    dbus_connection_close(watch);
    dbus_connection_unref(watch);
    return seen == 1 ? 0 : 1;
}
