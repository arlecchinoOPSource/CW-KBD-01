// Benchmarks the offline viewer in WKWebView, the engine Tauri uses on macOS.
// Build: swiftc -O bench/wkbench.swift -o /tmp/wkbench
// Run:   /tmp/wkbench viewer/CW-01-Oak.html [idleSeconds] [retina]   (prints one JSON object)
// Default screen is the menu-bar screen; `retina` picks the highest-density screen instead.
// Measures cold start (stage marks from viewer.js), process-tree memory and CPU
// (this host plus the WebKit helper processes it spawned), GPU utilisation and demo frame times.
import AppKit
import WebKit

let args = CommandLine.arguments
guard args.count > 1 else { print("usage: wkbench page.html [idleSeconds]"); exit(2) }
let page = URL(fileURLWithPath: args[1]).standardizedFileURL
let idleSeconds = args.count > 2 ? Double(args[2])! : 30
let wantRetina = args.count > 3 && args[3] == "retina"
let launch = Date()

func sh(_ cmd: String) -> String {
    let p = Process(); p.executableURL = URL(fileURLWithPath: "/bin/sh"); p.arguments = ["-c", cmd]
    let out = Pipe(); p.standardOutput = out; p.standardError = Pipe()
    try! p.run(); let data = out.fileHandleForReading.readDataToEndOfFile(); p.waitUntilExit()
    return String(decoding: data, as: UTF8.self)
}
func webkitPids() -> Set<Int> {
    Set(sh("pgrep -f 'com.apple.WebKit.(WebContent|GPU|Networking)'").split(separator: "\n").compactMap { Int($0) })
}
// Physical footprint in MB, the figure Activity Monitor shows as Memory.
func footprint(_ pid: Int) -> (now: Double, peak: Double) {
    func mb(_ s: Substring) -> Double {
        let v = Double(s.dropLast()) ?? 0
        switch s.last { case "G": return v * 1024; case "K": return v / 1024; default: return v }
    }
    var now = 0.0, peak = 0.0
    for line in sh("vmmap --summary \(pid) 2>/dev/null").split(separator: "\n") {
        let parts = line.split(separator: " ")
        if line.hasPrefix("Physical footprint (peak):"), let v = parts.last { peak = mb(v) }
        else if line.hasPrefix("Physical footprint:"), let v = parts.last { now = mb(v) }
    }
    return (now, peak)
}
func cpuSeconds(_ pids: [Int]) -> Double {
    let list = pids.map(String.init).joined(separator: ",")
    return sh("ps -o time= -p \(list)").split(separator: "\n").reduce(0) { sum, t in
        // [[dd-]hh:]mm:ss.ss
        sum + t.trimmingCharacters(in: .whitespaces).split(separator: ":").reduce(0) { $0 * 60 + (Double($1) ?? 0) }
    }
}
func gpuUtil() -> Double {
    let s = sh("ioreg -r -d 1 -w 0 -c AGXAccelerator | grep -o '\"Device Utilization %\"=[0-9]*' | head -1")
    return Double(s.split(separator: "=").last?.trimmingCharacters(in: .whitespacesAndNewlines) ?? "") ?? -1
}
func sleep(_ s: Double) async { try? await Task.sleep(nanoseconds: UInt64(s * 1e9)) }
func median(_ x: [Double]) -> Double { let s = x.sorted(); return s.isEmpty ? 0 : s[s.count / 2] }
func pct(_ x: [Double], _ p: Double) -> Double { let s = x.sorted(); return s.isEmpty ? 0 : s[min(s.count - 1, Int(Double(s.count) * p))] }

@MainActor final class Bench: NSObject {
    let before = webkitPids()
    var web: WKWebView!
    var window: NSWindow!
    var result: [String: Any] = [:]

    func js(_ code: String) async -> Any? {
        try? await web.callAsyncJavaScript(code, contentWorld: .page)
    }
    func tree() -> [Int] { [Int(getpid())] + webkitPids().subtracting(before).sorted() }
    func memory(_ key: String) {
        let m = tree().map(footprint)
        result[key] = ["total_mb": m.reduce(0) { $0 + $1.now }, "peak_sum_mb": m.reduce(0) { $0 + $1.peak }, "processes": m.count]
    }

    func run() async {
        let screen = wantRetina ? NSScreen.screens.max { $0.backingScaleFactor < $1.backingScaleFactor }! : NSScreen.screens[0]
        let origin = NSPoint(x: screen.frame.minX + 200, y: screen.frame.minY + 200)
        window = NSWindow(contentRect: NSRect(origin: origin, size: NSSize(width: 420, height: 480)), styleMask: [.titled], backing: .buffered, defer: false, screen: screen)
        web = WKWebView(frame: window.contentView!.bounds, configuration: WKWebViewConfiguration())
        // Floating keeps the window unoccluded; WebKit pauses requestAnimationFrame in hidden windows.
        window.level = .floating
        window.contentView = web; window.makeKeyAndOrderFront(nil); NSApp.activate(ignoringOtherApps: true)
        let t0 = Date()
        web.loadFileURL(page, allowingReadAccessTo: page.deletingLastPathComponent())
        while (await js("return !!window.player") as? Bool) != true {
            if Date().timeIntervalSince(t0) > 60 { result["error"] = "viewer not ready after 60 s"; return finish() }
            await sleep(0.005)
        }
        let ready = Date().timeIntervalSince(t0)
        let paint = await js("await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));return performance.now()") as? Double ?? 0
        let marks = await js("return Object.fromEntries(performance.getEntriesByType('mark').map(m=>[m.name.slice(3),Math.round(m.startTime)]))") ?? [:]
        result["cold_start"] = ["host_launch_to_ready_ms": Int(t0.timeIntervalSince(launch) * 1000) + Int(ready * 1000),
                                "load_to_ready_ms": Int(ready * 1000), "page_first_frame_ms": Int(paint), "page_marks_ms": marks]
        await sleep(3); memory("memory_after_load")

        // Idle: nothing should render. CPU over the whole process tree, GPU once a second.
        let pids = tree(); var c0 = cpuSeconds(pids); var gpu: [Double] = []
        for _ in 0..<Int(idleSeconds) { await sleep(1); gpu.append(gpuUtil()) }
        result["idle"] = ["seconds": idleSeconds, "cpu_percent": (cpuSeconds(pids) - c0) / idleSeconds * 100, "gpu_util_median": median(gpu), "gpu_util_max": gpu.max() ?? 0]

        // Demo: 15 s scripted loop. Frame intervals recorded in the page.
        _ = await js("""
            window.__f=[];let last=performance.now(),stop=last+15200
            const tick=n=>{__f.push(n-last);last=n;if(n<stop)requestAnimationFrame(tick)}
            document.querySelector('#demo').click();requestAnimationFrame(tick);return 0
            """)
        c0 = cpuSeconds(pids); gpu = []
        let d0 = Date()
        for _ in 0..<15 { await sleep(1); gpu.append(gpuUtil()) }
        let demoCpu = (cpuSeconds(pids) - c0) / Date().timeIntervalSince(d0) * 100
        memory("memory_during_demo")
        await sleep(1)
        let frames = (await js("return __f.slice(1)") as? [Double]) ?? []
        let stats = await js("return window.player.stats()") as? [String: Any] ?? [:]
        if frames.count < 600 { result["error"] = "demo recorded \(frames.count) frames; window hidden or throttled (\(await js("return document.visibilityState") ?? "?"))" }
        result["demo"] = ["frames": frames.count, "fps_mean": frames.isEmpty ? 0 : 1000 / (frames.reduce(0, +) / Double(frames.count)),
                          "frame_ms_p50": pct(frames, 0.5), "frame_ms_p95": pct(frames, 0.95), "frame_ms_p99": pct(frames, 0.99), "frame_ms_max": frames.max() ?? 0,
                          "frames_over_25ms": frames.filter { $0 > 25 }.count, "cpu_percent": demoCpu, "gpu_util_median": median(gpu), "gpu_util_max": gpu.max() ?? 0,
                          "draw_calls": stats["calls"] ?? -1, "triangles": stats["triangles"] ?? -1]
        finish()
    }
    func finish() {
        result["page"] = page.lastPathComponent
        result["window"] = "420x480 @\(window?.backingScaleFactor ?? 0)x"
        result["host"] = sh("sysctl -n machdep.cpu.brand_string").trimmingCharacters(in: .whitespacesAndNewlines) + ", macOS " + ProcessInfo.processInfo.operatingSystemVersionString
        let data = try! JSONSerialization.data(withJSONObject: result, options: [.sortedKeys])
        print(String(decoding: data, as: UTF8.self)); exit(result["error"] == nil ? 0 : 1)
    }
}

let app = NSApplication.shared
app.setActivationPolicy(.regular)
Task { @MainActor in await Bench().run() }
app.run()
