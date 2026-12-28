// Single-window diagnostic, included only in a temporary copy of Blood 0.0.25.
static WGPUQuerySet queries;
static WGPUBuffer resolve_buf, read_buf;
static bool timed_pass;
static atomic_int mapped;

static void request_timing(WGPUAdapter adapter, WGPUDeviceDescriptor *device) {
    WGPUAdapterInfo info = WGPU_ADAPTER_INFO_INIT;
    static const WGPUFeatureName feature = WGPUFeatureName_TimestampQuery;
    bool supported = wgpuAdapterHasFeature(adapter, feature);
    if (wgpuAdapterGetInfo(adapter, &info) != WGPUStatus_Success) abort();
    fprintf(stderr, "adapter type=%d backend=%d timestamp=%d %.*s %.*s\n",
        info.adapterType, info.backendType, supported, (int)info.device.length, info.device.data,
        (int)info.description.length, info.description.data);
    wgpuAdapterInfoFreeMembers(info);
    timed_pass = supported && getenv("PLASMA_GPU_TIMING");
    if (timed_pass) {
        device->requiredFeatures = &feature;
        device->requiredFeatureCount = 1;
    }
}

static void setup_timing(WGPUDevice device) {
    WGPUQuerySetDescriptor desc = WGPU_QUERY_SET_DESCRIPTOR_INIT;
    desc.type = WGPUQueryType_Timestamp;
    desc.count = 2;
    queries = wgpuDeviceCreateQuerySet(device, &desc);
    WGPUBufferDescriptor buf = WGPU_BUFFER_DESCRIPTOR_INIT;
    buf.size = 256;
    buf.usage = WGPUBufferUsage_QueryResolve | WGPUBufferUsage_CopySrc;
    resolve_buf = wgpuDeviceCreateBuffer(device, &buf);
    buf.usage = WGPUBufferUsage_MapRead | WGPUBufferUsage_CopyDst;
    read_buf = wgpuDeviceCreateBuffer(device, &buf);
}

static void on_mapped(WGPUMapAsyncStatus status, WGPUStringView msg, void *a, void *b) {
    (void)msg; (void)a; (void)b;
    atomic_store(&mapped, status == WGPUMapAsyncStatus_Success ? 1 : -1);
}

// Synchronous readback perturbs pacing. Never use this run for throughput.
static double pass_ns(WGPUDevice device, WGPUQueue queue) {
    WGPUBufferMapCallbackInfo cb = WGPU_BUFFER_MAP_CALLBACK_INFO_INIT;
    cb.mode = WGPUCallbackMode_AllowSpontaneous;
    cb.callback = on_mapped;
    atomic_store(&mapped, 0);
    wgpuBufferMapAsync(read_buf, WGPUMapMode_Read, 0, 16, cb);
    wgpuDevicePoll(device, true, NULL);
    if (atomic_load(&mapped) != 1) abort();
    const uint64_t *t = wgpuBufferGetConstMappedRange(read_buf, 0, 16);
    if (!t || t[1] < t[0]) abort();
    double ns = (double)(t[1] - t[0]) * wgpuQueueGetTimestampPeriod(queue);
    wgpuBufferUnmap(read_buf);
    return ns;
}
