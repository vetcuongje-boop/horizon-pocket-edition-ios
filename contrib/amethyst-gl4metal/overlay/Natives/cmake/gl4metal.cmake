# GL4Metal (congcq/gl4metal, fork: vetcuongje-boop/MetalFFL) for Amethyst.
#
# Included at the end of Natives/CMakeLists.txt by patches/0001-gl4metal-renderer.patch.
#
# The library is built from source, against Amethyst's own deployment target, so it runs on the
# same devices as the game. There is deliberately no prebuilt-binary mode: the only prebuilt
# gl4metal in circulation (HynisJE's) is built for iOS 26 and cannot be loaded on iOS 16-25.
#
#   git submodule add https://github.com/vetcuongje-boop/MetalFFL Natives/external/gl4metal
#   (its own submodules: congcq/glslang and congcq/SPIRV-Cross)
#
# Requires an iOS 26 SDK to compile: the sources reference MTL4 types inside
# @available(iOS 26.0, *) blocks, and those declarations only exist in a 26 SDK or newer.
# The resulting binary still deploys back to AMETHYST_GL4METAL_MIN_IOS.

set(GL4METAL_MIN_IOS "16.0" CACHE STRING "Minimum iOS the GL4Metal renderer deploys to")

set(GL4METAL_DIR "${CMAKE_CURRENT_LIST_DIR}/../external/gl4metal")

if(NOT EXISTS "${GL4METAL_DIR}/CMakeLists.txt")
  message(FATAL_ERROR
    "GL4Metal source is missing at ${GL4METAL_DIR}.\n"
    "Run: git submodule update --init --recursive Natives/external/gl4metal\n"
    "(and its own submodules: external/glslang, external/SPIRV-Cross)")
endif()

# gl4metal is a standalone project with its own CMakeLists and install rules, so build it out of
# tree with its own cache rather than add_subdirectory() (which would also import its
# glslang/SPIRV-Cross targets into the app's target namespace).
set(GL4METAL_BUILDDIR "${CMAKE_CURRENT_BINARY_DIR}/gl4metal")

add_custom_target(gl4metal ALL
  COMMAND ${CMAKE_COMMAND} -E echo "Building libgl4metal.dylib (iOS ${GL4METAL_MIN_IOS} target)"
  COMMAND ${CMAKE_COMMAND}
          -DCMAKE_BUILD_TYPE=${CMAKE_BUILD_TYPE}
          -DCMAKE_SYSTEM_NAME=Darwin
          -DCMAKE_SYSTEM_PROCESSOR=aarch64
          -DCMAKE_OSX_SYSROOT=${CMAKE_OSX_SYSROOT}
          -DCMAKE_OSX_ARCHITECTURES=arm64
          -DCMAKE_OSX_DEPLOYMENT_TARGET=${GL4METAL_MIN_IOS}
          # gl4metal appends a bare "-target arm64-apple-ios" to these, which would reset the
          # minimum to the SDK default; naming the version explicitly keeps flag order harmless.
          "-DCMAKE_C_FLAGS=-arch arm64 -target arm64-apple-ios${GL4METAL_MIN_IOS}"
          "-DCMAKE_CXX_FLAGS=-arch arm64 -target arm64-apple-ios${GL4METAL_MIN_IOS}"
          -S "${GL4METAL_DIR}"
          -B "${GL4METAL_BUILDDIR}"
  COMMAND ${CMAKE_COMMAND} --build "${GL4METAL_BUILDDIR}" --config ${CMAKE_BUILD_TYPE}
          --target gl4metal
  # The Makefile's `cp $(WORKINGDIR)/*.dylib .../Frameworks/` ships whatever lands here.
  COMMAND ${CMAKE_COMMAND} -E copy_if_different
          "${GL4METAL_BUILDDIR}/libgl4metal.dylib"
          "${CMAKE_CURRENT_BINARY_DIR}/libgl4metal.dylib"
  COMMENT "gl4metal: OpenGL 3.3 Core on Metal"
  VERBATIM)

# The deployment target is the whole point of the source build, so verify the binary rather than
# trusting the flags: a newer minimum is a dlopen miss on exactly the devices this is for.
add_custom_target(gl4metal_deploy_check ALL
  COMMAND ${CMAKE_COMMAND} -E echo "Verifying libgl4metal.dylib deploys to iOS ${GL4METAL_MIN_IOS}"
  COMMAND ${CMAKE_COMMAND} -E env python3
          ${CMAKE_CURRENT_LIST_DIR}/check_min_ios.py
          ${CMAKE_CURRENT_BINARY_DIR}/libgl4metal.dylib
          ${GL4METAL_MIN_IOS}
  COMMENT "gl4metal: deployment target check"
  VERBATIM)
add_dependencies(gl4metal_deploy_check gl4metal)

# Make the app depend on the renderer so a plain `cmake --build` produces both.
add_dependencies(AngelAuraAmethyst gl4metal gl4metal_deploy_check)
install(FILES "${CMAKE_CURRENT_BINARY_DIR}/libgl4metal.dylib" DESTINATION Frameworks
        OPTIONAL)
