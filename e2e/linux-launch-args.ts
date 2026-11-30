// Linux E2E runs under Xvfb in CI without a hardware GPU. Explicit SwiftShader
// avoids the renderer silently falling back when Chromium cannot use the GPU.
// The standalone Linux sandbox check is tracked in roadmap step 7.2.
export const linuxLaunchArgs =
  process.platform === "linux"
    ? ["--no-sandbox", "--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"]
    : [];
