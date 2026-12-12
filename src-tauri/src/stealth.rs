use crate::models::Fingerprint;
use rand::seq::SliceRandom;
use rand::Rng;
use std::fs;
use std::path::{Path, PathBuf};

pub fn generate_random_fingerprint(os: &str) -> Fingerprint {
    let mut rng = rand::thread_rng();
    let os_norm = os.to_lowercase();

    let (os_label, platform, user_agents, webgl_pairs): (
        &str,
        &str,
        Vec<&str>,
        Vec<(&str, &str)>,
    ) = if os_norm.contains("mac") {
        (
            "macos",
            "MacIntel",
            vec![
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_6_1) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36",
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 13_6_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/129.0.0.0 Safari/537.36",
            ],
            vec![
                ("Google Inc. (Apple)", "ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified Version)"),
                ("Google Inc. (Apple)", "ANGLE (Apple, ANGLE Metal Renderer: Apple M3, Unspecified Version)"),
                ("Google Inc. (Apple)", "ANGLE (Apple, ANGLE Metal Renderer: Apple M1 Pro, Unspecified Version)"),
            ],
        )
    } else if os_norm.contains("linux") {
        (
            "linux",
            "Linux x86_64",
            vec![
                "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
                "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36",
            ],
            vec![
                ("Google Inc. (Mesa)", "ANGLE (Mesa, Mesa Intel(R) UHD Graphics 630, OpenGL 4.6)"),
                ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060/PCIe/SSE2, OpenGL 4.6)"),
            ],
        )
    } else {
        (
            "windows",
            "Win32",
            vec![
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/129.0.0.0 Safari/537.36",
            ],
            vec![
                ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce RTX 3070 Direct3D11 vs_5_0 ps_5_0, D3D11)"),
                ("Google Inc. (NVIDIA)", "ANGLE (NVIDIA, NVIDIA GeForce RTX 4060 Direct3D11 vs_5_0 ps_5_0, D3D11)"),
                ("Google Inc. (AMD)", "ANGLE (AMD, AMD Radeon RX 6700 XT Direct3D11 vs_5_0 ps_5_0, D3D11)"),
                ("Google Inc. (Intel)", "ANGLE (Intel, Intel(R) Iris(R) Xe Graphics Direct3D11 vs_5_0 ps_5_0, D3D11)"),
            ],
        )
    };

    let resolutions = [(1920, 1080), (2560, 1440), (1536, 864), (1440, 900), (1680, 1050)];
    let cores = [4u32, 8, 12, 16];
    let memories = [4u32, 8, 16];

    let &(screen_width, screen_height) = resolutions.choose(&mut rng).unwrap();
    let &(webgl_vendor, webgl_renderer) = webgl_pairs.choose(&mut rng).unwrap();
    let &user_agent = user_agents.choose(&mut rng).unwrap();
    let &hardware_concurrency = cores.choose(&mut rng).unwrap();
    let &device_memory = memories.choose(&mut rng).unwrap();

    Fingerprint {
        os: os_label.to_string(),
        user_agent: user_agent.to_string(),
        platform: platform.to_string(),
        screen_width,
        screen_height,
        hardware_concurrency,
        device_memory,
        webgl_vendor: webgl_vendor.to_string(),
        webgl_renderer: webgl_renderer.to_string(),
        canvas_noise_seed: rng.gen_range(1000..9999999),
        audio_noise_seed: rng.gen_range(1000..9999999),
        webrtc_mode: "altered".to_string(),
        timezone: "America/New_York".to_string(),
        locale: "en-US".to_string(),
        do_not_track: false,
    }
}

/// Worker-safe WebGL + navigator spoofing script injected into Web Workers / Service Workers
/// so OffscreenCanvas WebGL in workers matches the main window fingerprint (prevents CreepJS mismatches).
pub fn build_worker_stealth_js(fp: &Fingerprint) -> Result<String, String> {
    let fp_json = serde_json::to_string(fp).map_err(|e| e.to_string())?;
    Ok(format!(
        r#"(() => {{
  if (self.__belugaWorkerStealth) return;
  try {{ Object.defineProperty(self, '__belugaWorkerStealth', {{ value: true }}); }} catch (_) {{}}
  const cfg = {fp_json};

  const defineProp = (obj, prop, value) => {{
    try {{
      Object.defineProperty(obj, prop, {{ get: () => value, configurable: true }});
    }} catch (_) {{}}
  }};

  if (typeof WorkerNavigator !== 'undefined') {{
    if (cfg.userAgent) defineProp(WorkerNavigator.prototype, 'userAgent', cfg.userAgent);
    if (cfg.platform) defineProp(WorkerNavigator.prototype, 'platform', cfg.platform);
    if (cfg.hardwareConcurrency) defineProp(WorkerNavigator.prototype, 'hardwareConcurrency', cfg.hardwareConcurrency);
    if (cfg.deviceMemory) defineProp(WorkerNavigator.prototype, 'deviceMemory', cfg.deviceMemory);
    if (cfg.locale) {{
      defineProp(WorkerNavigator.prototype, 'language', cfg.locale);
      defineProp(WorkerNavigator.prototype, 'languages', Object.freeze([cfg.locale, cfg.locale.split('-')[0]]));
    }}
  }}

  const patchWebGLProto = (proto) => {{
    if (!proto || !proto.getParameter || proto.__belugaWebGLPatched) return;
    proto.getParameter = new Proxy(proto.getParameter, {{
      apply(target, thisArg, args) {{
        const param = args[0];
        if (param === 37445 && cfg.webglVendor) return cfg.webglVendor;
        if (param === 37446 && cfg.webglRenderer) return cfg.webglRenderer;
        if (param === 7936) return 'WebKit';
        if (param === 7937) return 'WebKit WebGL';
        return Reflect.apply(target, thisArg, args);
      }}
    }});
    try {{ Object.defineProperty(proto, '__belugaWebGLPatched', {{ value: true }}); }} catch (_) {{}}
  }};

  if (typeof WebGLRenderingContext !== 'undefined') patchWebGLProto(WebGLRenderingContext.prototype);
  if (typeof WebGL2RenderingContext !== 'undefined') patchWebGLProto(WebGL2RenderingContext.prototype);

  if (typeof OffscreenCanvas !== 'undefined' && OffscreenCanvas.prototype.getContext) {{
    OffscreenCanvas.prototype.getContext = new Proxy(OffscreenCanvas.prototype.getContext, {{
      apply(target, thisArg, args) {{
        const ctx = Reflect.apply(target, thisArg, args);
        if (ctx && typeof args[0] === 'string' && args[0].toLowerCase().includes('webgl')) {{
          try {{
            const protoCtx = Object.getPrototypeOf(ctx);
            if (protoCtx) patchWebGLProto(protoCtx);
          }} catch (_) {{}}
        }}
        return ctx;
      }}
    }});
  }}
}})();"#,
        fp_json = fp_json
    ))
}

/// Builds the stealth JavaScript payload used both by CDP (`Page.addScriptToEvaluateOnNewDocument`)
/// and by the bundled `beluga-stealth` MV3 extension.
pub fn build_stealth_js(fp: &Fingerprint) -> Result<String, String> {
    let fp_json = serde_json::to_string(fp).map_err(|e| e.to_string())?;

    Ok(format!(
        r#"(() => {{
  if (window.__belugaStealthApplied) return;
  try {{ Object.defineProperty(window, '__belugaStealthApplied', {{ value: true }}); }} catch (_) {{}}

  const cfg = {fp_json};

  const defineProp = (obj, prop, value) => {{
    try {{
      Object.defineProperty(obj, prop, {{
        get: () => value,
        configurable: true
      }});
    }} catch (_) {{}}
  }};

  // 1. Hide webdriver & spoof navigator properties
  defineProp(Navigator.prototype, 'webdriver', undefined);
  if (cfg.userAgent) defineProp(Navigator.prototype, 'userAgent', cfg.userAgent);
  if (cfg.platform) defineProp(Navigator.prototype, 'platform', cfg.platform);
  if (cfg.hardwareConcurrency) defineProp(Navigator.prototype, 'hardwareConcurrency', cfg.hardwareConcurrency);
  if (cfg.deviceMemory) defineProp(Navigator.prototype, 'deviceMemory', cfg.deviceMemory);
  if (cfg.locale) {{
    defineProp(Navigator.prototype, 'language', cfg.locale);
    defineProp(Navigator.prototype, 'languages', Object.freeze([cfg.locale, cfg.locale.split('-')[0]]));
  }}
  defineProp(Navigator.prototype, 'doNotTrack', cfg.doNotTrack ? '1' : null);

  // 2. Screen dimensions
  if (cfg.screenWidth && cfg.screenHeight) {{
    defineProp(Screen.prototype, 'width', cfg.screenWidth);
    defineProp(Screen.prototype, 'height', cfg.screenHeight);
    defineProp(Screen.prototype, 'availWidth', cfg.screenWidth);
    defineProp(Screen.prototype, 'availHeight', cfg.screenHeight - 40);
  }}

  // 3. WebGL vendor & renderer spoofing using Proxy (preserves native .toString() & .name)
  const patchWebGLProto = (proto) => {{
    if (!proto || !proto.getParameter || proto.__belugaWebGLPatched) return;
    proto.getParameter = new Proxy(proto.getParameter, {{
      apply(target, thisArg, args) {{
        const param = args[0];
        if (param === 37445 && cfg.webglVendor) return cfg.webglVendor;   // UNMASKED_VENDOR_WEBGL
        if (param === 37446 && cfg.webglRenderer) return cfg.webglRenderer; // UNMASKED_RENDERER_WEBGL
        if (param === 7936) return 'WebKit';                                // VENDOR (masked)
        if (param === 7937) return 'WebKit WebGL';                          // RENDERER (masked)
        return Reflect.apply(target, thisArg, args);
      }}
    }});
    try {{ Object.defineProperty(proto, '__belugaWebGLPatched', {{ value: true }}); }} catch (_) {{}}
  }};

  if (typeof WebGLRenderingContext !== 'undefined') patchWebGLProto(WebGLRenderingContext.prototype);
  if (typeof WebGL2RenderingContext !== 'undefined') patchWebGLProto(WebGL2RenderingContext.prototype);

  const patchGetContext = (proto) => {{
    if (!proto || !proto.getContext || proto.__belugaCtxPatched) return;
    proto.getContext = new Proxy(proto.getContext, {{
      apply(target, thisArg, args) {{
        const ctx = Reflect.apply(target, thisArg, args);
        if (ctx && typeof args[0] === 'string' && args[0].toLowerCase().includes('webgl')) {{
          try {{
            const protoCtx = Object.getPrototypeOf(ctx);
            if (protoCtx) patchWebGLProto(protoCtx);
          }} catch (_) {{}}
        }}
        return ctx;
      }}
    }});
    try {{ Object.defineProperty(proto, '__belugaCtxPatched', {{ value: true }}); }} catch (_) {{}}
  }};
  if (typeof HTMLCanvasElement !== 'undefined') patchGetContext(HTMLCanvasElement.prototype);
  if (typeof OffscreenCanvas !== 'undefined') patchGetContext(OffscreenCanvas.prototype);

  // 4. Deterministic Canvas noise
  const seed = (cfg.canvasNoiseSeed || 1337) % 251;
  HTMLCanvasElement.prototype.toDataURL = new Proxy(HTMLCanvasElement.prototype.toDataURL, {{
    apply(target, thisArg, args) {{
      try {{
        const ctx = thisArg.getContext('2d');
        if (ctx && thisArg.width > 0 && thisArg.height > 0) {{
          const w = Math.min(thisArg.width, 16);
          const h = Math.min(thisArg.height, 16);
          const img = ctx.getImageData(0, 0, w, h);
          for (let i = 0; i < img.data.length; i += 4) {{
            img.data[i] = (img.data[i] + ((seed + i) % 3) - 1) & 255;
          }}
          ctx.putImageData(img, 0, 0);
        }}
      }} catch (_) {{}}
      return Reflect.apply(target, thisArg, args);
    }}
  }});

  // 5. Deterministic AudioContext noise
  const audioSeed = ((cfg.audioNoiseSeed || 4242) % 1000) * 1e-7;
  if (typeof AudioBuffer !== 'undefined' && AudioBuffer.prototype.getChannelData) {{
    AudioBuffer.prototype.getChannelData = new Proxy(AudioBuffer.prototype.getChannelData, {{
      apply(target, thisArg, args) {{
        const data = Reflect.apply(target, thisArg, args);
        if (data && data.length > 0 && !data.__belugaNoised) {{
          for (let i = 0; i < Math.min(data.length, 100); i += 10) {{
            data[i] = data[i] + audioSeed;
          }}
          try {{ Object.defineProperty(data, '__belugaNoised', {{ value: true }}); }} catch (_) {{}}
        }}
        return data;
      }}
    }});
  }}

  // 6. Timezone override via Intl.DateTimeFormat
  if (cfg.timezone && typeof Intl !== 'undefined' && Intl.DateTimeFormat) {{
    Intl.DateTimeFormat.prototype.resolvedOptions = new Proxy(Intl.DateTimeFormat.prototype.resolvedOptions, {{
      apply(target, thisArg, args) {{
        const opts = Reflect.apply(target, thisArg, args);
        opts.timeZone = cfg.timezone;
        return opts;
      }}
    }});
  }}

  // 7. WebRTC leak protection
  if (cfg.webrtcMode === 'disabled') {{
    try {{
      window.RTCPeerConnection = undefined;
      window.webkitRTCPeerConnection = undefined;
      window.RTCDataChannel = undefined;
    }} catch (_) {{}}
  }} else if (cfg.webrtcMode === 'altered') {{
    try {{
      const OrigRTC = window.RTCPeerConnection || window.webkitRTCPeerConnection;
      if (OrigRTC) {{
        const stripLeaks = (sdp) => {{
          if (typeof sdp !== 'string') return sdp;
          return sdp
            .split('\r\n')
            .filter((line) => !/^a=candidate:.*\b(srflx|prflx|host)\b/i.test(line))
            .join('\r\n');
        }};

        const WrappedRTC = new Proxy(OrigRTC, {{
          construct(target, args) {{
            if (args[0] && typeof args[0] === 'object') {{
              args[0] = Object.assign({{}}, args[0], {{ iceTransportPolicy: 'relay' }});
            }} else {{
              args = [{{ iceTransportPolicy: 'relay' }}];
            }}
            const pc = Reflect.construct(target, args);
            const origAddEvent = pc.addEventListener.bind(pc);
            pc.addEventListener = function(type, listener, opts) {{
              if (type === 'icecandidate' && typeof listener === 'function') {{
                return origAddEvent(type, function(ev) {{
                  if (ev && ev.candidate && ev.candidate.candidate && /\b(srflx|prflx|host)\b/i.test(ev.candidate.candidate)) {{
                    return;
                  }}
                  return listener.apply(this, arguments);
                }}, opts);
              }}
              return origAddEvent(type, listener, opts);
            }};
            const origCreateOffer = pc.createOffer.bind(pc);
            pc.createOffer = async function() {{
              const offer = await origCreateOffer.apply(this, arguments);
              if (offer && offer.sdp) offer.sdp = stripLeaks(offer.sdp);
              return offer;
            }};
            return pc;
          }}
        }});
        window.RTCPeerConnection = WrappedRTC;
        if (window.webkitRTCPeerConnection) window.webkitRTCPeerConnection = WrappedRTC;
      }}
    }} catch (_) {{}}
  }}
}})();
"#,
        fp_json = fp_json
    ))
}

pub fn write_stealth_extension(profile_dir: &Path, fp: &Fingerprint) -> Result<PathBuf, String> {
    let ext_dir = profile_dir.join("beluga-stealth");
    fs::create_dir_all(&ext_dir)
        .map_err(|e| format!("Failed to create stealth extension dir: {}", e))?;

    let manifest = r#"{
  "manifest_version": 3,
  "name": "Beluga Stealth",
  "version": "1.2.0",
  "description": "Beluga per-profile fingerprint protection",
  "content_scripts": [
    {
      "matches": ["<all_urls>"],
      "js": ["inject.js"],
      "run_at": "document_start",
      "all_frames": true,
      "match_about_blank": true,
      "world": "MAIN"
    }
  ]
}"#;

    let inject_js = build_stealth_js(fp)?;

    fs::write(ext_dir.join("manifest.json"), manifest)
        .map_err(|e| format!("Failed to write manifest.json: {}", e))?;
    fs::write(ext_dir.join("inject.js"), inject_js)
        .map_err(|e| format!("Failed to write inject.js: {}", e))?;

    Ok(ext_dir)
}
