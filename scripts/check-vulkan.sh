#!/bin/sh
# Linux opt-in regression test. Requires a working Vulkan ICD, e.g. lavapipe.
set -eu
unset DISPLAY WAYLAND_DISPLAY
export __EGL_VENDOR_LIBRARY_FILENAMES=/dev/null
render() {
    cargo run --quiet -p orvett --features render --example triangle -- --offscreen /dev/null
}
# Missing EGL vendors must not prevent Vulkan initialization.
render
# Missing Vulkan drivers must return the engine error, not a wgpu-hal panic.
export VK_DRIVER_FILES=/dev/null VK_ICD_FILENAMES=/dev/null
status=0
output=$(render 2>&1) || status=$?
printf '%s\n' "$output"
test "$status" -eq 1
printf '%s\n' "$output" | grep -q 'no compatible GPU adapter'
