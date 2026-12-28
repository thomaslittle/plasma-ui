// Stable source feature marker for launchers staging the complete bridge.
#define PLASMA_ATSPI_SLIDER_VALUE_V1 1

// Read committed values. Blood's desktop action ABI has no set-range event.
typedef struct {
    PlasmaNode parent;
    float current, minimum, maximum;
    gchar *formatted;
} PlasmaSlider;
typedef PlasmaNodeClass PlasmaSliderClass;
static void slider_iface(AtkValueIface *iface);
G_DEFINE_TYPE_WITH_CODE(PlasmaSlider, plasma_slider, plasma_node_get_type(),
                        G_IMPLEMENT_INTERFACE(ATK_TYPE_VALUE, slider_iface))

static void slider_finalize(GObject *obj) {
    g_free(((PlasmaSlider *)obj)->formatted);
    G_OBJECT_CLASS(plasma_slider_parent_class)->finalize(obj);
}

static void plasma_slider_class_init(PlasmaSliderClass *cls) {
    G_OBJECT_CLASS(cls)->finalize = slider_finalize;
}

static void plasma_slider_init(PlasmaSlider *slider) { (void)slider; }

static void slider_value(AtkValue *obj, gdouble *number, gchar **text) {
    PlasmaSlider *slider = (PlasmaSlider *)obj;
    if (number) *number = slider->current;
    if (text) *text = g_strdup(slider->formatted);
}

static AtkRange *slider_range(AtkValue *obj) {
    PlasmaSlider *slider = (PlasmaSlider *)obj;
    if (!slider->parent.host) return NULL;
    return atk_range_new(slider->minimum, slider->maximum, NULL);
}

static void slider_iface(AtkValueIface *iface) {
    iface->get_value_and_text = slider_value;
    iface->get_range = slider_range;
}

// Preserve the declaration's f32 bit patterns, including negative decibels.
static float slider_number(uint32_t bits) {
    float value;
    memcpy(&value, &bits, sizeof(value));
    return value;
}

static void slider_update(PlasmaSlider *slider, const UiA11yNode *n, gchar *text) {
    float current = slider_number(n->pos_in_set);
    float minimum = slider_number(n->set_size);
    float maximum = slider_number(n->pad);
    bool changed = slider->current != current || slider->minimum != minimum ||
        slider->maximum != maximum || g_strcmp0(slider->formatted, text);
    if (!changed) { g_free(text); return; }
    slider->current = current;
    slider->minimum = minimum;
    slider->maximum = maximum;
    g_free(slider->formatted);
    slider->formatted = text;
    if (atk_object_get_parent(ATK_OBJECT(slider))) {
        g_signal_emit_by_name(slider, "value-changed", (double)current, text);
        // AT-SPI readers subscribe to property-change:accessible-value.
        g_object_notify(G_OBJECT(slider), "accessible-value");
    }
}
