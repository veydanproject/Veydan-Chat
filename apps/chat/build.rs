// SPDX-FileCopyrightText: 2026 Veydan Project
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms of the licence (its section 7): NOTICE.md

fn main() {
    // The Java side of the engine of calls, on Android (the product's build
    // script alone can ask the linker for it).
    veydan_build_cfg::android_webrtc_jni_exports();
    // Its Objective-C categories, on macOS (ROO-869: without -ObjC
    // the process dies before `main`).
    veydan_build_cfg::darwin_webrtc_objc();
    tauri_build::build()
}
