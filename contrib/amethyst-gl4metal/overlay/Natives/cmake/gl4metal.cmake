# GL4Metal (congcq/gl4metal, fork: vetcuongje-boop/MetalFFL) for Amethyst.
#
# Included at the end of Natives/CMakeLists.txt by patches/0001-gl4metal-renderer.patch.
#
# The renderer ships as a prebuilt dylib, like the other four renderers do: it belongs in
# Natives/resources/Frameworks/ next to libgl4es_114.dylib, which the Makefile already copies into
# the app bundle with `cp -R $(SOURCEDIR)/Natives/resources/*`.
#
# The binary is HynisJE's dev build (CI run 47609040534), LC_BUILD_VERSION minos 14.0, so it loads
# on iOS 16 and up. Building gl4metal here instead would need an iOS 26 SDK for no gain, and the
# only other prebuilt in circulation (HynisJE main) is minos 26.0 and cannot load below iOS 26.
#
#   ./Natives/fetch-gl4metal.sh                   # writes Natives/resources/Frameworks/libgl4metal.dylib
# (Or let the Build IPA workflow do it: it clones congcq/HynisJE@dev when the library is absent.)
#
# Set AMETHYST_GL4METAL_BUNDLED=OFF to build without the renderer; the option then disappears from
# the renderer list rather than failing at launch.

set(GL4METAL_MIN_IOS "16.0" CACHE STRING "Minimum iOS the GL4Metal renderer deploys to")

set(GL4METAL_LIB "${CMAKE_CURRENT_LIST_DIR}/../resources/Frameworks/libgl4metal.dylib")

option(AMETHYST_GL4METAL_BUNDLED "Ship libgl4metal.dylib" ON)

if(AMETHYST_GL4METAL_BUNDLED)
  if(NOT EXISTS "${GL4METAL_LIB}")
    message(FATAL_ERROR
      "AMETHYST_GL4METAL_BUNDLED is ON but ${GL4METAL_LIB} is missing.\n"
      "Fetch it with: ./Natives/fetch-gl4metal.sh\n"
      "or configure with -DAMETHYST_GL4METAL_BUNDLED=OFF.")
  endif()

  # Fail here, not at run time: a dylib whose minimum is newer than the deployment target is
  # invisible - the app builds, and the library simply never loads on the devices it was meant for.
  # check_min_ios.py reads the Mach-O's LC_BUILD_VERSION.
  execute_process(
    COMMAND python3 "${CMAKE_CURRENT_LIST_DIR}/check_min_ios.py" "${GL4METAL_LIB}" "${GL4METAL_MIN_IOS}"
    RESULT_VARIABLE gl4metal_check
    OUTPUT_VARIABLE gl4metal_check_output
    ERROR_VARIABLE gl4metal_check_output)
  message(STATUS "${gl4metal_check_output}")
  if(NOT gl4metal_check EQUAL 0)
    message(FATAL_ERROR "libgl4metal.dylib does not deploy to iOS ${GL4METAL_MIN_IOS} or lower")
  endif()

  # It is already inside Natives/resources/, which the payload step copies wholesale, so there is
  # nothing to stage; this only keeps a copy in the build dir for anything that looks there (the
  # development workflow uploads build/*.dylib when it runs).
  configure_file("${GL4METAL_LIB}" "${CMAKE_CURRENT_BINARY_DIR}/libgl4metal.dylib" COPYONLY)
endif()
