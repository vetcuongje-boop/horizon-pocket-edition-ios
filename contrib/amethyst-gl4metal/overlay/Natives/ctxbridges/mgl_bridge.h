#pragma once

// GL4Metal backend for Amethyst.
//
// gl4metal (congcq/gl4metal, forked as vetcuongje-boop/MetalFFL) is not EGL and not GLES: it
// exports OpenGL 3.3 Core Profile entry points directly and draws into a CAMetalLayer given with
// `glMakeCurrent(void *metalLayer)`, presenting in `glSwapBuffers()`. There is therefore no
// egl* call to shim: this bridge only implements the hooks egl_bridge.m dispatches to
// (`br_init`, `br_init_context`, `br_make_current`, `br_swap_buffers`, `br_swap_interval`,
// `br_terminate`).
//
// Built from source at Natives/external/gl4metal (see Natives/cmake/gl4metal.cmake) with a
// deployment target of iOS 16, so it runs on the same devices as Amethyst itself.

#import <QuartzCore/QuartzCore.h>

#include <stdbool.h>

// True when this device can run the renderer: iOS 16 or newer and a Metal device present, and the
// library loads. The list of renderers is filtered by this, so the option never appears where
// running it would only fail at launch.
bool wmgl_is_available(void);

// The library's minimum OS. On anything newer than that gl4metal's Metal 4 command path is
// available in principle; below it, this sets GL4METAL_DISABLE_METAL4=1 so no Metal 4 object is
// ever created on an OS that does not have the API.
void wmgl_prepare_environment(void);

void set_mgl_bridge_tbl(void);
