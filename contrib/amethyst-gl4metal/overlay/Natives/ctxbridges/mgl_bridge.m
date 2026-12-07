#import "mgl_bridge.h"

#import "SurfaceViewController.h"

#include <dlfcn.h>
#include <stdlib.h>

#include "bridge_tbl.h"
#include "utils.h"

// The renderer is built from source (Natives/cmake/gl4metal.cmake) against Amethyst's own
// deployment target, but it is still loaded by name so that an app whose Frameworks folder does
// not carry libgl4metal.dylib keeps working: a missing library is a normal "unavailable" answer.
static mgl_library handle;
static bool wmgl_loaded = false;

// Must match AMETHYST_GL4METAL_MIN_IOS in Natives/cmake/gl4metal.cmake. gl4metal's Metal 4
// command path is API_AVAILABLE(iOS 26); below that the library still runs, on its classic Metal
// path, which is the whole of its rendering except compute/transfer dispatches.
static const int wmgl_min_ios = 16;

static bool wmgl_load(void) {
    if (wmgl_loaded) return handle.glMakeCurrent != NULL && handle.glSwapBuffers != NULL;
    wmgl_loaded = true;

    void *dl_handle = dlopen("@rpath/libgl4metal.dylib", RTLD_GLOBAL | RTLD_NOW);
    if (!dl_handle) {
        NSDebugLog(@"GL4Metal: cannot load libgl4metal.dylib: %s", dlerror());
        return false;
    }

    handle.gl4metalInit = (bool (*)(void))dlsym(dl_handle, "gl4metalInit");
    handle.glMakeCurrent = (void (*)(void *))dlsym(dl_handle, "glMakeCurrent");
    handle.glSwapBuffers = (void (*)(void))dlsym(dl_handle, "glSwapBuffers");
    handle.glSwapInterval = (void (*)(int))dlsym(dl_handle, "glSwapInterval");

    if (!handle.gl4metalInit || !handle.glMakeCurrent || !handle.glSwapBuffers) {
        NSDebugLog(@"GL4Metal: libgl4metal.dylib is missing gl4metalInit/glMakeCurrent/glSwapBuffers");
        handle.glMakeCurrent = NULL;
        handle.glSwapBuffers = NULL;
        return false;
    }
    return true;
}

void wmgl_prepare_environment(void) {
    if (@available(iOS 26.0, *)) {
        // The caller's choice: let gl4metal probe its Metal 4 path (it still requires an Apple7
        // GPU and the Metal4 feature set, and falls back to classic Metal otherwise).
        return;
    }
    // Never create a Metal 4 object on an OS without the API, even if the library was built with
    // a newer SDK than this deployment target.
    setenv("GL4METAL_DISABLE_METAL4", "1", 1);
}

bool wmgl_is_available(void) {
    // The library's own minimum, not the game's: they are wired together in the CMake file, and
    // raising this one without raising the other only produces a dlopen that cannot succeed.
    if (NSProcessInfo.processInfo.operatingSystemVersion.majorVersion < wmgl_min_ios) return false;
    if (!MTLCreateSystemDefaultDevice()) return false;
    return wmgl_load();
}

static bool mgl_init(void) {
    if (!wmgl_load()) return false;
    wmgl_prepare_environment();
    // gl4metalInit() builds the calling thread's Metal context: MTLContext is thread_local and
    // the initialization flag is too, so this must run on the thread that will issue GL work,
    // which is why it is called again from mgl_make_current() rather than cached globally.
    return handle.gl4metalInit();
}

static basic_render_window_t *mgl_init_context(basic_render_window_t *share) {
    mgl_render_window_t *bundle = calloc(1, sizeof(mgl_render_window_t));
    if (!bundle) return NULL;

    // GameSurfaceView returns CAMetalLayer for every renderer that is not OSMesa/Zink.
    // glMakeCurrent(nil) is a no-op instead of a failure, so a nil layer must be reported here.
    CALayer *layer = SurfaceViewController.surface.layer;
    if (![layer isKindOfClass:CAMetalLayer.class]) {
        NSDebugLog(@"GL4Metal: surface layer is %@, expected CAMetalLayer", layer.class);
        free(bundle);
        return NULL;
    }

    bundle->layer = (__bridge void *)layer;
    bundle->context = (void *)1; // gl4metal owns the context; nothing to keep here
    return (basic_render_window_t *)bundle;
}

static void mgl_make_current(basic_render_window_t *bundle) {
    if (!bundle) {
        if (handle.glMakeCurrent) handle.glMakeCurrent(NULL);
        currentBundle = NULL;
        return;
    }

    mgl_render_window_t *mgl_bundle = (mgl_render_window_t *)bundle;

    // The GL context is per thread, so initialize again whenever a thread first makes this
    // window current; gl4metalInit() is idempotent per thread.
    if (!handle.gl4metalInit || !handle.gl4metalInit()) {
        NSDebugLog(@"GL4Metal: failed to initialize this thread's Metal context");
        currentBundle = NULL;
        return;
    }
    if (!handle.glMakeCurrent || !mgl_bundle->layer) {
        NSDebugLog(@"GL4Metal: cannot make a context current (no entry point or no layer)");
        currentBundle = NULL;
        return;
    }

    handle.glMakeCurrent(mgl_bundle->layer);
    currentBundle = bundle;
}

static void mgl_swap_buffers(void) {
    if (!currentBundle) return;
    if (handle.glSwapBuffers) handle.glSwapBuffers();
}

static void mgl_swap_interval(int interval) {
    // gl4metal's own glSwapInterval is a stub (pacing comes from the CAMetalLayer), and
    // pojavSwapInterval() is called on the JVM thread, not the render thread that owns ctx.
    // Leave presentation pacing to the layer rather than sending an interval to another ctx.
    (void)interval;
}

static void mgl_terminate(void) {
    // gl4metal keeps its per-thread context until the thread exits; there is no destroy entry
    // point to call. Detach the bridge so a later renderer switch starts from a clean table.
    currentBundle = NULL;
}

void set_mgl_bridge_tbl(void) {
    br_init = mgl_init;
    br_init_context = (br_init_context_t)mgl_init_context;
    br_make_current = (br_make_current_t)mgl_make_current;
    br_swap_buffers = mgl_swap_buffers;
    br_swap_interval = mgl_swap_interval;
    br_terminate = mgl_terminate;
}
