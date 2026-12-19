(() => {
  const REPO = "getsolaris/winmino";
  const RELEASE_FALLBACK = `https://github.com/${REPO}/releases/latest`;
  const CURL_CMD = 'curl -s -X POST "http://127.0.0.1:47821/trigger?auto=1"';

  const MESSAGES = {
    en: {
      "nav.sandbox": "Playground",
      "nav.pieces": "Pieces",
      "nav.hook": "Webhook",
      "nav.download": "Download",
      "hero.title": "Dominoes, right on top<br />of your open windows.",
      "hero.lead":
        "A tiny menubar physics toy for macOS and Windows. Line up dominoes, marbles, ramps, and portals on your real desktop windows whenever you're waiting on <code>Thinking…</code> or a slow build.",
      "hero.dlDefault": "Download Winmino",
      "hero.dlMacArm": "Download for macOS",
      "hero.dlMacIntel": "Download for macOS",
      "hero.dlWin": "Download for Windows",
      "hero.allPlatforms": "Intel Mac & Windows",
      "reel.soundOn": "Sound",
      "reel.soundOff": "Mute",
      "reel.caption":
        "Captured live on macOS — 4 real windows, Rapier2D physics at 60fps, instant <code>⌘⇧R</code> Replay, and <code>Inertia</code> window drag.",
      "reel.raw": "1080p MP4 ↗",
      "sandbox.title": "Try it on two mock windows",
      "sandbox.desc":
        "Click a domino to tip it, click a window’s top edge to place more, or <strong>drag the upper window’s titlebar</strong> to shove dominoes with Inertia.",
      "sandbox.push": "Knock Over",
      "sandbox.replay": "Replay",
      "sandbox.inertia": "Inertia",
      "sandbox.attach": "Attach",
      "sandbox.musical": "♪ Scale",
      "sandbox.clack": "Clack",
      "sandbox.mute": "Off",
      "sandbox.goalReached": "Goal Bell",
      "sandbox.goalMeta": "{fallen} fallen · {seconds}s",
      "sandbox.footLeft": "Click edge to place · Click domino to tip · Drag window titlebar to move",
      "sandbox.keyPush": "Push",
      "sandbox.keyReplay": "Replay",
      "pieces.title": "What you can place",
      "pieces.desc":
        "Three domino weights and seven Rube Goldberg contraptions, simulated in Rust with Rapier2D and clipped to visible window ledges across all monitors.",
      "pieces.dominoesLabel": "3 Dominoes",
      "pieces.gadgetsLabel": "7 Gadgets",
      "pieces.engineLabel": "Under the hood",
      "pieces.classic.name": "Classic",
      "pieces.classic.full": "Classic",
      "pieces.classic.desc": "Balanced ivory tile for predictable spacing and crisp clacks.",
      "pieces.heavy.name": "Steel",
      "pieces.heavy.full": "Heavy Steel",
      "pieces.heavy.desc": "High-density slab that plows through stacked or wide setups.",
      "pieces.light.name": "Light",
      "pieces.light.full": "Light",
      "pieces.light.desc": "Featherweight, bouncy amber tile for fast cascades.",
      "pieces.marble.name": "Marble",
      "pieces.marble.desc": "Rolls along window ledges and launches off corners in parabolic arcs.",
      "pieces.ramp.name": "Ramp",
      "pieces.ramp.desc": "Bridges gaps between open windows or accelerates marbles down inclines.",
      "pieces.trampoline.name": "Trampoline",
      "pieces.trampoline.desc": "High-restitution spring pad that bounces falling items onto higher windows.",
      "pieces.seesaw.name": "Seesaw",
      "pieces.seesaw.desc": "Revolute-joint lever that catapults the opposite side on impact.",
      "pieces.spinner.name": "Spinner",
      "pieces.spinner.desc": "Free-spinning 4-blade pinwheel that bats and redirects falling pieces.",
      "pieces.portal.name": "Portal",
      "pieces.portal.desc": "Paired entry/exit warps for cross-window teleports and infinite loops.",
      "pieces.bell.name": "Goal Bell",
      "pieces.bell.desc": "Rings with harmonic chimes, confetti, and a fallen count + timer readout.",
      "notes.monitors.title": "Multi-monitor & Z-order",
      "notes.monitors.desc":
        "Unions all connected displays, resizes on hot-plug, and clips occluded spans behind front windows.",
      "notes.gravity.title": "1G · Moon · Auto Slow-Mo",
      "notes.gravity.desc":
        "Switch gravity on the fly and get brief slow-motion highlights on trampoline launches, warps, and goal strikes.",
      "notes.audio.title": "Procedural Web Audio",
      "notes.audio.desc":
        "Zero bundled audio files — synthesized ceramic clacks or an ascending C-major pentatonic marimba scale.",
      "notes.courses.title": "Auto-Fill & JSON Courses",
      "notes.courses.desc":
        "Generate a multi-window course in one click, or export and share screen-normalized course JSON via clipboard.",
      "hook.title": "Hook it into your build or AI agent",
      "hook.desc":
        "Toggle the local trigger hook in the menubar popover to run a cascade automatically when Claude Code, tests, or a build finishes. Passing <code>?auto=1</code> fills your open windows first if the board is empty.",
      "hook.security":
        "Binds strictly to <code>127.0.0.1</code> with <code>Origin</code> header CSRF rejection — unreachable from your network or browser tabs.",
      "hook.copy": "Copy",
      "hook.copied": "Copied",
      "keys.title": "Click-through by default",
      "keys.desc":
        "Every click passes straight to your real apps until you hold the trigger hotkey or toggle Place Mode. Hotkeys are customizable in the popover.",
      "keys.place": "Place domino / gadget",
      "keys.leftDrag": "Click / Drag",
      "keys.push": "Push / knock over",
      "keys.rightDrag": "Right-drag",
      "keys.erase": "Erase items",
      "keys.whileActive": "while placing",
      "keys.flip": "Flip direction",
      "keys.orWheel": "or Wheel",
      "keys.toggle": "Toggle Place Mode",
      "keys.replay": "Replay snapshot",
      "keys.clear": "Clear all",
      "dl.title": "Download",
      "dl.desc":
        "Native Tauri 2 + Rust binaries (~3–7 MB) with built-in auto-updates. macOS builds are signed and notarized with Apple Developer ID.",
      "dl.releases": "All releases & notes on GitHub ↗",
      "dl.macArm": "macOS · Apple Silicon",
      "dl.macIntel": "macOS · Intel",
      "dl.win": "Windows · x64",
      "dl.thisDevice": "This Mac",
      "dl.thisPc": "This PC",
      "dl.getDmg": ".dmg",
      "footer.issues": "Issues",
    },
    ko: {
      "nav.sandbox": "미니 체험",
      "nav.pieces": "구성",
      "nav.hook": "웹훅",
      "nav.download": "다운로드",
      "hero.title": "열려 있는 창 위에<br />도미노를 세우세요.",
      "hero.lead":
        "macOS와 Windows용 가벼운 메뉴바 물리 장난감입니다. AI 에이전트가 <code>Thinking…</code>에 멈춰 있거나 빌드가 길어질 때, 지금 띄워둔 창들을 그대로 코스로 써보세요.",
      "hero.dlDefault": "Winmino 다운로드",
      "hero.dlMacArm": "macOS 다운로드",
      "hero.dlMacIntel": "macOS 다운로드",
      "hero.dlWin": "Windows 다운로드",
      "hero.allPlatforms": "Intel Mac · Windows",
      "reel.soundOn": "소리",
      "reel.soundOff": "음소거",
      "reel.caption":
        "macOS 실사용 녹화 — 실제 창 4개 위 60fps Rapier2D 물리, <code>⌘⇧R</code> 즉시 리플레이, <code>Inertia</code> 창 드래그.",
      "reel.raw": "1080p 원본 MP4 ↗",
      "sandbox.title": "두 개의 창 위에서 바로 굴려보기",
      "sandbox.desc":
        "도미노를 클릭해 쓰러뜨리거나, 창 상단 빈 곳에 새 도미노를 세워보세요. <strong>위쪽 창 제목바를 좌우로 툭 드래그</strong>하면 관성(Inertia)으로 도미노를 밀어낼 수 있습니다.",
      "sandbox.push": "넘어뜨리기",
      "sandbox.replay": "다시 세우기",
      "sandbox.inertia": "관성",
      "sandbox.attach": "고정",
      "sandbox.musical": "♪ 음계",
      "sandbox.clack": "타격음",
      "sandbox.mute": "끄기",
      "sandbox.goalReached": "피니시 벨",
      "sandbox.goalMeta": "{fallen}개 쓰러짐 · {seconds}초",
      "sandbox.footLeft": "창 상단 클릭: 배치 · 도미노 클릭: 밀기 · 위쪽 창 제목바 드래그: 창 이동",
      "sandbox.keyPush": "밀기",
      "sandbox.keyReplay": "리플레이",
      "pieces.title": "배치할 수 있는 것들",
      "pieces.desc":
        "세 가지 무게의 도미노와 일곱 가지 루브 골드버그 장치가 Rust Rapier2D 위에서 동작하며, 연결된 모든 모니터의 보이는 창 경계에만 깔끔하게 스냅됩니다.",
      "pieces.dominoesLabel": "도미노 3종",
      "pieces.gadgetsLabel": "기믹 7종",
      "pieces.engineLabel": "동작 방식",
      "pieces.classic.name": "클래식",
      "pieces.classic.full": "클래식",
      "pieces.classic.desc": "균형 잡힌 무게감과 경쾌한 타격음의 기본 아이보리 도미노.",
      "pieces.heavy.name": "스틸",
      "pieces.heavy.full": "헤비 스틸",
      "pieces.heavy.desc": "밀도와 운동량이 높아 묵직한 구조도 밀어내는 강철 도미노.",
      "pieces.light.name": "라이트",
      "pieces.light.full": "라이트",
      "pieces.light.desc": "가볍고 탄성이 있어 빠르게 연쇄 전도되는 앰버 도미노.",
      "pieces.marble.name": "구슬",
      "pieces.marble.desc": "창 상단을 굴러가다 모서리에서 포물선을 그리며 낙하합니다.",
      "pieces.ramp.name": "경사로",
      "pieces.ramp.desc": "창과 창 사이의 빈 공간을 잇거나 구슬을 가속합니다.",
      "pieces.trampoline.name": "트램펄린",
      "pieces.trampoline.desc": "떨어지는 물체를 더 높은 인접 창으로 튕겨 올립니다.",
      "pieces.seesaw.name": "시소",
      "pieces.seesaw.desc": "회전축 지렛대 구조로 반대편 물체를 쏘아 올립니다.",
      "pieces.spinner.name": "풍차",
      "pieces.spinner.desc": "자유 회전하는 4날 풍차로 낙하 경로를 바꿉니다.",
      "pieces.portal.name": "포털",
      "pieces.portal.desc": "쌍으로 연결된 입구·출구 포털로 다른 창으로 순간이동합니다.",
      "pieces.bell.name": "피니시 벨",
      "pieces.bell.desc": "닿으면 하모닉 종소리·컨페티와 함께 쓰러진 개수·소요 시간을 띄웁니다.",
      "notes.monitors.title": "멀티 모니터 & Z-order 클리핑",
      "notes.monitors.desc":
        "연결된 디스플레이를 자동 통합하고 핫플러그 시 리사이즈하며, 앞 창에 가려진 구간은 제외합니다.",
      "notes.gravity.title": "1G · 달 중력 · 자동 슬로우",
      "notes.gravity.desc":
        "중력 프리셋을 바로 전환하고 트램펄린 점프·포털·피니시 순간에 자동 슬로우모션을 연출합니다.",
      "notes.audio.title": "프로시저럴 Web Audio",
      "notes.audio.desc":
        "별도 음원 파일 없이 타격음과 상승하는 C-메이저 펜타토닉 마림바 음계를 실시간 합성합니다.",
      "notes.courses.title": "자동 배치 & 코스 JSON",
      "notes.courses.desc":
        "버튼 한 번으로 열린 창에 코스를 자동 생성하거나, 화면 정규화 JSON으로 복사·공유합니다.",
      "hook.title": "빌드나 AI 에이전트 완료 시 자동 실행",
      "hook.desc":
        "메뉴바 팝오버에서 로컬 트리거 훅을 켜면 Claude Code, 테스트, 빌드 명령이 끝나는 순간 도미노가 쓰러집니다. <code>?auto=1</code>을 붙이면 화면이 비어 있을 때 자동 배치 후 바로 실행합니다.",
      "hook.security":
        "<code>127.0.0.1</code> 로컬 루프백에만 바인딩되며 <code>Origin</code> 헤더 검증으로 브라우저 CSRF를 차단합니다.",
      "hook.copy": "복사",
      "hook.copied": "복사됨",
      "keys.title": "평소에는 완전 클릭 투과",
      "keys.desc":
        "트리거 단축키를 누르거나 배치 모드를 켜기 전까지 모든 클릭은 아래 앱으로 그대로 통과합니다. 트리거 키는 팝오버에서 바꿀 수 있습니다.",
      "keys.place": "도미노 / 기믹 배치",
      "keys.leftDrag": "클릭 / 드래그",
      "keys.push": "도미노 밀기",
      "keys.rightDrag": "우클릭 드래그",
      "keys.erase": "항목 지우기",
      "keys.whileActive": "배치 중 누르기",
      "keys.flip": "방향 전환",
      "keys.orWheel": "또는 휠",
      "keys.toggle": "배치 모드 토글",
      "keys.replay": "리플레이 (복원)",
      "keys.clear": "모두 비우기",
      "dl.title": "다운로드",
      "dl.desc":
        "Electron 없이 가벼운 Tauri 2 + Rust 네이티브 바이너리(~3~7 MB)이며 앱 내 자동 업데이트를 지원합니다. macOS 빌드는 Apple Developer ID 서명·공증이 완료되어 있습니다.",
      "dl.releases": "GitHub 전체 릴리즈 및 변경 이력 ↗",
      "dl.macArm": "macOS · Apple Silicon",
      "dl.macIntel": "macOS · Intel",
      "dl.win": "Windows · x64",
      "dl.thisDevice": "현재 Mac",
      "dl.thisPc": "현재 PC",
      "dl.getDmg": ".dmg",
      "footer.issues": "이슈",
    },
  };

  let currentLang = detectInitialLang();
  let detectedPlatform = detectPlatform();
  let releaseData = null;

  function detectInitialLang() {
    try {
      const saved = localStorage.getItem("winmino_site_lang");
      if (saved === "en" || saved === "ko") return saved;
    } catch {
      // Ignore storage access restrictions
    }
    const navLang = (navigator.language || "en").toLowerCase();
    return navLang.startsWith("ko") ? "ko" : "en";
  }

  function detectPlatform() {
    const ua = navigator.userAgent || "";
    const platform =
      (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || "";
    if (/win/i.test(platform) || /windows/i.test(ua)) return "win-x64";
    return "mac-arm64";
  }

  function t(key, vars) {
    const dict = MESSAGES[currentLang] || MESSAGES.en;
    let value = dict[key] ?? MESSAGES.en[key] ?? key;
    if (vars) {
      for (const [k, v] of Object.entries(vars)) {
        value = value.replace(`{${k}}`, String(v));
      }
    }
    return value;
  }

  function formatBytes(bytes) {
    if (!Number.isFinite(bytes) || bytes <= 0) return "";
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  }

  function applyTranslations() {
    document.documentElement.lang = currentLang;
    document.title =
      currentLang === "ko" ? "Winmino — 데스크톱 창 위 도미노" : "Winmino — Desktop Window Dominoes";

    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (!key) return;
      const val = t(key);
      if (val.includes("<")) {
        el.innerHTML = val;
      } else {
        el.textContent = val;
      }
    });

    document.querySelectorAll(".lang-link").forEach((btn) => {
      const active = btn.getAttribute("data-lang") === currentLang;
      btn.classList.toggle("is-active", active);
      btn.setAttribute("aria-pressed", String(active));
    });

    updateDownloadLinks();
    updateVideoMuteLabel();
  }

  function updateDownloadLinks() {
    const btn = document.getElementById("hero-dl-btn");
    const label = document.getElementById("hero-dl-label");
    const sub = document.getElementById("hero-dl-sub");
    const tag = (releaseData && releaseData.tag) || "v0.2.0";

    if (btn && label && sub) {
      if (detectedPlatform === "win-x64") {
        const asset = releaseData && releaseData.winExe;
        label.textContent = t("hero.dlWin");
        sub.textContent = `${tag} · x64-setup.exe · ${(asset && formatBytes(asset.size)) || "3.4 MB"}`;
        btn.setAttribute("href", (asset && asset.url) || RELEASE_FALLBACK);
      } else {
        const asset = releaseData && releaseData.macArm;
        label.textContent = t("hero.dlMacArm");
        sub.textContent = `${tag} · Apple Silicon .dmg · ${(asset && formatBytes(asset.size)) || "7.2 MB"}`;
        btn.setAttribute("href", (asset && asset.url) || RELEASE_FALLBACK);
      }
    }

    document.querySelectorAll(".dl-row").forEach((row) => {
      const isCurrent = row.getAttribute("data-platform") === detectedPlatform;
      row.classList.toggle("is-current", isCurrent);
      const badge = row.querySelector(".this-device");
      if (badge) badge.classList.toggle("is-hidden", !isCurrent);
    });
  }

  async function hydrateLatestRelease() {
    try {
      const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
        headers: { Accept: "application/vnd.github+json" },
      });
      if (!res.ok) return;
      const data = await res.json();
      const tag = data.tag_name;
      const assets = Array.isArray(data.assets) ? data.assets : [];

      const findAsset = (re) =>
        assets.find((a) => typeof a.name === "string" && re.test(a.name) && !a.name.endsWith(".sig"));

      const macArm = findAsset(/aarch64\.dmg$/i);
      const macX64 = findAsset(/x64\.dmg$/i);
      const winExe = findAsset(/x64-setup\.exe$/i);
      const winMsi = findAsset(/x64.*\.msi$/i);

      releaseData = {
        tag,
        macArm: macArm && { name: macArm.name, size: macArm.size, url: macArm.browser_download_url },
        macX64: macX64 && { name: macX64.name, size: macX64.size, url: macX64.browser_download_url },
        winExe: winExe && { name: winExe.name, size: winExe.size, url: winExe.browser_download_url },
        winMsi: winMsi && { name: winMsi.name, size: winMsi.size, url: winMsi.browser_download_url },
      };

      if (tag) {
        const fv = document.getElementById("footer-version");
        if (fv) fv.textContent = tag;
      }

      const bind = (prefix, asset) => {
        if (!asset) return;
        const f = document.getElementById(`${prefix}-file`);
        const s = document.getElementById(`${prefix}-size`);
        const l = document.getElementById(`${prefix}-link`);
        if (f) f.textContent = asset.name;
        if (s) s.textContent = formatBytes(asset.size);
        if (l) l.setAttribute("href", asset.url);
      };

      bind("dl-mac-arm", releaseData.macArm);
      bind("dl-mac-x64", releaseData.macX64);
      bind("dl-win-exe", releaseData.winExe);

      if (releaseData.winMsi) {
        const msi = document.getElementById("dl-win-msi-link");
        if (msi) msi.setAttribute("href", releaseData.winMsi.url);
      }

      updateDownloadLinks();
    } catch {
      // Static fallbacks remain valid
    }
  }

  // Video reel controls
  const video = document.getElementById("demo-video");
  const playBtn = document.getElementById("video-play-btn");
  const muteBtn = document.getElementById("video-mute-btn");
  const iconPause = document.getElementById("icon-pause");
  const iconPlay = document.getElementById("icon-play");
  const iconMuted = document.getElementById("icon-muted");
  const iconUnmuted = document.getElementById("icon-unmuted");
  const muteLabel = document.getElementById("video-mute-label");

  function updateVideoPlayIcons() {
    if (!video || !iconPause || !iconPlay || !playBtn) return;
    const paused = video.paused;
    iconPause.classList.toggle("is-hidden", paused);
    iconPlay.classList.toggle("is-hidden", !paused);
    playBtn.setAttribute("aria-label", paused ? "Play demo video" : "Pause demo video");
  }

  function updateVideoMuteLabel() {
    if (!video || !iconMuted || !iconUnmuted || !muteLabel || !muteBtn) return;
    const muted = video.muted;
    iconMuted.classList.toggle("is-hidden", !muted);
    iconUnmuted.classList.toggle("is-hidden", muted);
    muteLabel.textContent = t(muted ? "reel.soundOn" : "reel.soundOff");
    muteBtn.setAttribute("aria-label", muted ? "Unmute demo video" : "Mute demo video");
  }

  if (video && playBtn && muteBtn) {
    playBtn.addEventListener("click", () => {
      if (video.paused) video.play().catch(() => {});
      else video.pause();
      updateVideoPlayIcons();
    });

    muteBtn.addEventListener("click", () => {
      video.muted = !video.muted;
      if (!video.muted && video.paused) video.play().catch(() => {});
      updateVideoMuteLabel();
      updateVideoPlayIcons();
    });

    video.addEventListener("play", updateVideoPlayIcons);
    video.addEventListener("pause", updateVideoPlayIcons);
  }

  // Copy curl snippet
  const copyBtn = document.getElementById("copy-curl-btn");
  const copyLabel = document.getElementById("copy-curl-label");
  let copyTimer = null;

  if (copyBtn && copyLabel) {
    copyBtn.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(CURL_CMD);
      } catch {
        const ta = document.createElement("textarea");
        ta.value = CURL_CMD;
        ta.style.position = "fixed";
        ta.style.opacity = "0";
        document.body.appendChild(ta);
        ta.select();
        document.execCommand("copy");
        document.body.removeChild(ta);
      }
      copyLabel.textContent = t("hook.copied");
      clearTimeout(copyTimer);
      copyTimer = setTimeout(() => {
        copyLabel.textContent = t("hook.copy");
      }, 1600);
    });
  }

  document.querySelectorAll(".lang-link").forEach((btn) => {
    btn.addEventListener("click", () => {
      const next = btn.getAttribute("data-lang");
      if (next !== "en" && next !== "ko") return;
      currentLang = next;
      try {
        localStorage.setItem("winmino_site_lang", next);
      } catch {
        // Ignore
      }
      applyTranslations();
    });
  });

  // =========================================================================
  // Procedural Web Audio (C-major pentatonic marimba + ceramic/steel clack)
  // =========================================================================
  const PENTATONIC_HZ = [
    261.63, 293.66, 329.63, 392.0, 440.0, 523.25, 587.33, 659.25, 783.99, 880.0, 1046.5, 1174.66,
    1318.51, 1567.98,
  ];

  class MiniAudio {
    constructor() {
      this.ctx = null;
      this.noiseBuffer = null;
      this.mode = "musical";
      this.step = 0;
    }

    ensure() {
      if (this.mode === "off") return null;
      if (!this.ctx) {
        const Ctor = window.AudioContext || window.webkitAudioContext;
        if (!Ctor) return null;
        this.ctx = new Ctor();
        const len = Math.floor(this.ctx.sampleRate * 0.05);
        const buf = this.ctx.createBuffer(1, len, this.ctx.sampleRate);
        const ch = buf.getChannelData(0);
        for (let i = 0; i < len; i++) {
          ch[i] = (Math.random() * 2 - 1) * Math.exp(-i / (len * 0.22));
        }
        this.noiseBuffer = buf;
      }
      if (this.ctx.state === "suspended") this.ctx.resume().catch(() => {});
      return this.ctx;
    }

    resetScale() {
      this.step = 0;
    }

    playDomino(variant) {
      const ctx = this.ensure();
      if (!ctx) return;
      const now = ctx.currentTime;

      if (this.mode === "musical") {
        const freq = PENTATONIC_HZ[this.step % PENTATONIC_HZ.length];
        this.step += 1;

        const osc = ctx.createOscillator();
        const over = ctx.createOscillator();
        const g = ctx.createGain();
        const og = ctx.createGain();

        osc.type = "triangle";
        osc.frequency.setValueAtTime(freq, now);
        over.type = "sine";
        over.frequency.setValueAtTime(freq * 2, now);

        g.gain.setValueAtTime(0.001, now);
        g.gain.exponentialRampToValueAtTime(0.2, now + 0.005);
        g.gain.exponentialRampToValueAtTime(0.0008, now + 0.24);

        og.gain.setValueAtTime(0.001, now);
        og.gain.exponentialRampToValueAtTime(0.055, now + 0.004);
        og.gain.exponentialRampToValueAtTime(0.0008, now + 0.12);

        osc.connect(g);
        over.connect(og);
        g.connect(ctx.destination);
        og.connect(ctx.destination);

        osc.start(now);
        over.start(now);
        osc.stop(now + 0.26);
        over.stop(now + 0.14);
        return;
      }

      const baseHz = variant === "heavy" ? 300 : variant === "amber" ? 680 : 510;
      const jitter = 0.94 + Math.random() * 0.12;
      const osc = ctx.createOscillator();
      const g = ctx.createGain();
      osc.type = "triangle";
      osc.frequency.setValueAtTime(baseHz * jitter, now);
      osc.frequency.exponentialRampToValueAtTime(baseHz * 0.42, now + 0.045);
      g.gain.setValueAtTime(0.18, now);
      g.gain.exponentialRampToValueAtTime(0.001, now + 0.055);
      osc.connect(g);
      g.connect(ctx.destination);
      osc.start(now);
      osc.stop(now + 0.06);

      if (this.noiseBuffer) {
        const src = ctx.createBufferSource();
        src.buffer = this.noiseBuffer;
        const filter = ctx.createBiquadFilter();
        filter.type = "bandpass";
        filter.frequency.setValueAtTime(variant === "heavy" ? 1300 : 2400, now);
        filter.Q.setValueAtTime(2.0, now);
        const ng = ctx.createGain();
        ng.gain.setValueAtTime(0.13, now);
        ng.gain.exponentialRampToValueAtTime(0.001, now + 0.035);
        src.connect(filter);
        filter.connect(ng);
        ng.connect(ctx.destination);
        src.start(now);
      }
    }

    playPlace() {
      const ctx = this.ensure();
      if (!ctx) return;
      const now = ctx.currentTime;
      const osc = ctx.createOscillator();
      const g = ctx.createGain();
      osc.type = "sine";
      osc.frequency.setValueAtTime(440, now);
      osc.frequency.exponentialRampToValueAtTime(660, now + 0.04);
      g.gain.setValueAtTime(0.09, now);
      g.gain.exponentialRampToValueAtTime(0.001, now + 0.05);
      osc.connect(g);
      g.connect(ctx.destination);
      osc.start(now);
      osc.stop(now + 0.055);
    }

    playMarbleClink() {
      const ctx = this.ensure();
      if (!ctx) return;
      const now = ctx.currentTime;
      const osc = ctx.createOscillator();
      const g = ctx.createGain();
      osc.type = "sine";
      osc.frequency.setValueAtTime(1160, now);
      osc.frequency.exponentialRampToValueAtTime(840, now + 0.08);
      g.gain.setValueAtTime(0.12, now);
      g.gain.exponentialRampToValueAtTime(0.001, now + 0.09);
      osc.connect(g);
      g.connect(ctx.destination);
      osc.start(now);
      osc.stop(now + 0.095);
    }

    playGoalBell() {
      const ctx = this.ensure();
      if (!ctx) return;
      const now = ctx.currentTime;
      [698.46, 1046.5, 1760.0].forEach((f, idx) => {
        const osc = ctx.createOscillator();
        const g = ctx.createGain();
        osc.type = "sine";
        osc.frequency.setValueAtTime(f, now);
        const peak = idx === 0 ? 0.19 : idx === 1 ? 0.12 : 0.055;
        g.gain.setValueAtTime(0.001, now);
        g.gain.exponentialRampToValueAtTime(peak, now + 0.008);
        g.gain.exponentialRampToValueAtTime(0.0008, now + (idx === 0 ? 0.85 : 0.55));
        osc.connect(g);
        g.connect(ctx.destination);
        osc.start(now);
        osc.stop(now + 0.9);
      });
    }
  }

  // =========================================================================
  // Interactive Mock Desktop Playground (Draggable Window + Inertia / Attach)
  // =========================================================================
  const canvas = document.getElementById("playground-canvas");
  const ctx2d = canvas ? canvas.getContext("2d") : null;
  const toppleBtn = document.getElementById("pg-topple");
  const replayBtn = document.getElementById("pg-replay");
  const fallenEl = document.getElementById("pg-fallen");
  const totalEl = document.getElementById("pg-total");
  const toastEl = document.getElementById("pg-toast");
  const toastMetaEl = document.getElementById("pg-toast-meta");

  const CONFETTI_COLORS = ["#f2b44c", "#f4efe4", "#3b82f6", "#22c55e", "#ef4444"];
  const miniAudio = new MiniAudio();

  if (canvas && ctx2d) {
    let width = 920;
    let height = 390;
    let dpr = window.devicePixelRatio || 1;

    const VIRTUAL_W = 920;
    const VIRTUAL_H = 390;
    const DOMINO_H = 44;
    const DOMINO_W = 11;

    const WIN1_DEFAULT_X = 62;
    const WIN1 = { x: WIN1_DEFAULT_X, y: 132, w: 364, h: 184, title: "Claude Code — Thinking…" };
    const WIN2 = { x: 472, y: 224, w: 382, h: 142, title: "Terminal — cargo build" };
    const BELL_OFFSET = 40;

    let selectedPiece = "classic";
    let motionMode = "inertia"; // inertia | attach
    let dominoes = [];
    let marble = null;
    let bell = null;
    let particles = [];
    let runStartMs = null;

    let pointerV = { x: -100, y: -100, inside: false };
    let hoverDominoIdx = -1;
    let draggingWin1 = false;
    let dragOffsetX = 0;
    let lastDragX = 0;
    let dragMoved = false;

    function getRamp() {
      const x1 = WIN1.x + WIN1.w + 4;
      const y1 = WIN1.y + 30;
      const x2 = Math.max(x1 + 56, WIN2.x + 36);
      const y2 = WIN2.y - 8;
      return { x1, y1, x2, y2 };
    }

    function getBellX() {
      return WIN2.x + WIN2.w - BELL_OFFSET;
    }

    function buildDefaultCourse() {
      WIN1.x = WIN1_DEFAULT_X;
      dominoes = [];

      for (let i = 0; i < 7; i++) {
        dominoes.push({
          win: 1,
          relX: 38 + i * 40,
          angle: 0,
          omega: 0,
          variant: i === 3 || i === 6 ? "amber" : "classic",
          hitNext: false,
          counted: false,
        });
      }

      for (let i = 0; i < 7; i++) {
        dominoes.push({
          win: 2,
          relX: 60 + i * 39,
          angle: 0,
          omega: 0,
          variant: i === 2 ? "heavy" : i === 5 ? "amber" : "classic",
          hitNext: false,
          counted: false,
        });
      }

      resetEntitiesOnly();
    }

    function resetEntitiesOnly() {
      WIN1.x = WIN1_DEFAULT_X;
      dominoes.forEach((d) => {
        d.angle = 0;
        d.omega = 0;
        d.hitNext = false;
        d.counted = false;
      });
      marble = {
        x: WIN1.x + WIN1.w - 30,
        y: WIN1.y - 9.5,
        vx: 0,
        vy: 0,
        r: 9.5,
        active: false,
        state: "idle",
        rot: 0,
      };
      bell = { angle: 0, omega: 0, rung: false };
      particles = [];
      runStartMs = null;
      miniAudio.resetScale();
      if (toastEl) toastEl.classList.remove("is-visible");
      updateCounters();
    }

    function dominoWorldX(d) {
      return (d.win === 1 ? WIN1.x : WIN2.x) + d.relX;
    }

    function dominoWorldY(d) {
      return d.win === 1 ? WIN1.y : WIN2.y;
    }

    function updateCounters() {
      const fallen = dominoes.filter((d) => d.counted).length;
      if (fallenEl) fallenEl.textContent = String(fallen);
      if (totalEl) totalEl.textContent = String(dominoes.length);
    }

    function spawnSparks(x, y, color, count) {
      for (let i = 0; i < count; i++) {
        const a = -Math.PI * Math.random();
        const speed = 30 + Math.random() * 80;
        particles.push({
          x,
          y,
          vx: Math.cos(a) * speed,
          vy: Math.sin(a) * speed - 18,
          life: 0.4 + Math.random() * 0.22,
          maxLife: 0.62,
          size: 1.8 + Math.random() * 1.8,
          color,
          confetti: false,
        });
      }
    }

    function spawnConfetti(x, y) {
      for (let i = 0; i < 34; i++) {
        const a = -Math.PI * 0.15 - Math.random() * Math.PI * 0.7;
        const speed = 100 + Math.random() * 195;
        particles.push({
          x,
          y,
          vx: Math.cos(a) * speed,
          vy: Math.sin(a) * speed - 35,
          life: 1.3 + Math.random() * 0.75,
          maxLife: 2.05,
          size: 4 + Math.random() * 3,
          color: CONFETTI_COLORS[i % CONFETTI_COLORS.length],
          confetti: true,
          rot: Math.random() * Math.PI,
          vrot: (Math.random() - 0.5) * 9,
        });
      }
    }

    function knockDomino(idx, dir = 1) {
      const d = dominoes[idx];
      if (!d || Math.abs(d.angle) > 0.15) return;
      if (runStartMs === null) runStartMs = performance.now();
      d.omega = dir * 3.7;
      d.angle = dir * 0.04;
      miniAudio.playDomino(d.variant);
      spawnSparks(
        dominoWorldX(d),
        dominoWorldY(d) - DOMINO_H * 0.65,
        d.variant === "amber" ? "#f2b44c" : "#f4efe4",
        4
      );
    }

    function triggerTopple() {
      if (dominoes.some((d) => Math.abs(d.angle) > 0.15)) {
        resetEntitiesOnly();
      }
      const win1Sorted = dominoes
        .map((d, idx) => ({ d, idx }))
        .filter((o) => o.d.win === 1)
        .sort((a, b) => a.d.relX - b.d.relX);
      if (win1Sorted.length > 0) {
        knockDomino(win1Sorted[0].idx, 1);
      }
    }

    function resize() {
      const rect = canvas.getBoundingClientRect();
      width = Math.max(300, rect.width);
      height = Math.max(240, rect.height);
      dpr = window.devicePixelRatio || 1;
      canvas.width = Math.round(width * dpr);
      canvas.height = Math.round(height * dpr);
    }

    function toVirtual(clientX, clientY) {
      const rect = canvas.getBoundingClientRect();
      const scale = Math.min(rect.width / VIRTUAL_W, rect.height / VIRTUAL_H);
      const offsetX = (rect.width - VIRTUAL_W * scale) * 0.5;
      const offsetY = (rect.height - VIRTUAL_H * scale) * 0.5;
      return {
        x: (clientX - rect.left - offsetX) / scale,
        y: (clientY - rect.top - offsetY) / scale,
      };
    }

    function isOverWin1Titlebar(vx, vy) {
      return vx >= WIN1.x && vx <= WIN1.x + WIN1.w && vy >= WIN1.y && vy <= WIN1.y + 30;
    }

    function findDominoAt(vx, vy) {
      for (let i = 0; i < dominoes.length; i++) {
        const d = dominoes[i];
        const dx = dominoWorldX(d);
        const dy = dominoWorldY(d);
        if (Math.abs(vx - dx) <= 15 && vy >= dy - DOMINO_H - 10 && vy <= dy + 6) {
          return i;
        }
      }
      return -1;
    }

    function getGhostPlacement(vx, vy) {
      if (draggingWin1 || hoverDominoIdx !== -1) return null;
      const checkWin = (win, winId, maxRelX) => {
        const relX = vx - win.x;
        if (relX >= 18 && relX <= maxRelX && Math.abs(vy - win.y) <= 38) {
          const tooClose = dominoes.some((d) => d.win === winId && Math.abs(d.relX - relX) < 17);
          if (!tooClose && dominoes.length < 28) {
            return { win: winId, relX, x: win.x + relX, y: win.y };
          }
        }
        return null;
      };
      return (
        checkWin(WIN1, 1, WIN1.w - 52) ||
        checkWin(WIN2, 2, WIN2.w - BELL_OFFSET - 32)
      );
    }

    function stepPhysics(dt) {
      const ramp = getRamp();
      const bellX = getBellX();

      for (const winId of [1, 2]) {
        const group = dominoes
          .filter((d) => d.win === winId)
          .sort((a, b) => a.relX - b.relX);

        for (let i = 0; i < group.length; i++) {
          const d = group[i];
          const next = group[i + 1];
          const prev = group[i - 1];

          if (Math.abs(d.angle) > 0.008 || Math.abs(d.omega) > 0.01) {
            const gravTorque = 19.8 * Math.sin(d.angle);
            d.omega += gravTorque * dt;
            d.angle += d.omega * dt;

            if (!d.counted && Math.abs(d.angle) > 0.42) {
              d.counted = true;
              updateCounters();
            }

            if (d.angle > 0 && next) {
              const spacing = next.relX - d.relX;
              const contactAngle = Math.min(
                1.2,
                Math.max(0.24, Math.asin(Math.min(0.95, (spacing - DOMINO_W) / DOMINO_H)))
              );
              if (!d.hitNext && d.angle >= contactAngle) {
                d.hitNext = true;
                const boost = d.variant === "heavy" ? 1.24 : d.variant === "amber" ? 1.1 : 1.04;
                next.omega = Math.max(next.omega, Math.max(3.3, d.omega * 0.88 * boost));
                next.angle = Math.max(next.angle, 0.04);
                miniAudio.playDomino(next.variant);
                spawnSparks(
                  dominoWorldX(next) - DOMINO_W * 0.5,
                  dominoWorldY(next) - DOMINO_H * 0.65,
                  next.variant === "amber" ? "#f2b44c" : "#f4efe4",
                  4
                );
              }
              const maxAngle = Math.min(Math.PI * 0.44, next.angle + 0.34);
              if (d.angle > maxAngle) {
                d.angle = maxAngle;
                d.omega *= 0.2;
              }
            }

            if (d.angle < 0 && prev) {
              const spacing = d.relX - prev.relX;
              const contactAngle = Math.min(
                1.2,
                Math.max(0.24, Math.asin(Math.min(0.95, (spacing - DOMINO_W) / DOMINO_H)))
              );
              if (!d.hitNext && Math.abs(d.angle) >= contactAngle) {
                d.hitNext = true;
                prev.omega = Math.min(prev.omega, -Math.max(3.3, Math.abs(d.omega) * 0.88));
                prev.angle = Math.min(prev.angle, -0.04);
                miniAudio.playDomino(prev.variant);
              }
              const minAngle = Math.max(-Math.PI * 0.44, prev.angle - 0.34);
              if (d.angle < minAngle) {
                d.angle = minAngle;
                d.omega *= 0.2;
              }
            }

            if (!next && d.angle > Math.PI * 0.475) {
              d.angle = Math.PI * 0.475;
              d.omega = 0;
            }
            if (!prev && d.angle < -Math.PI * 0.475) {
              d.angle = -Math.PI * 0.475;
              d.omega = 0;
            }

            if (winId === 1 && !next && !marble.active && d.angle > 0.42) {
              const tipX = dominoWorldX(d) + Math.sin(d.angle) * DOMINO_H;
              if (tipX >= marble.x - marble.r - 4) {
                marble.active = true;
                marble.state = "win1";
                marble.vx = 190;
                marble.vy = 0;
                miniAudio.playMarbleClink();
                spawnSparks(marble.x - marble.r, marble.y, "#93c5fd", 6);
              }
            }

            if (winId === 2 && !next && !bell.rung && d.angle > 0.46) {
              const tipX = dominoWorldX(d) + Math.sin(d.angle) * DOMINO_H;
              if (tipX >= bellX - 24) {
                bell.rung = true;
                bell.omega = 12;
                miniAudio.playGoalBell();
                spawnConfetti(bellX, WIN2.y - 26);

                if (toastEl && toastMetaEl) {
                  const fallen = dominoes.filter((item) => item.counted || Math.abs(item.angle) > 0.3).length;
                  const sec = runStartMs ? ((performance.now() - runStartMs) / 1000).toFixed(1) : "1.8";
                  toastMetaEl.textContent = t("sandbox.goalMeta", { fallen, seconds: sec });
                  toastEl.classList.add("is-visible");
                }
              }
            }
          }
        }
      }

      if (!marble.active) {
        marble.x = WIN1.x + WIN1.w - 30;
        marble.y = WIN1.y - marble.r;
      } else if (marble.state === "win1") {
        marble.x += marble.vx * dt;
        marble.rot += (marble.vx * dt) / marble.r;
        if (marble.x > WIN1.x + WIN1.w + 2) {
          marble.state = "air1";
          marble.vy = 20;
        }
      } else if (marble.state === "air1") {
        marble.vy += 680 * dt;
        marble.x += marble.vx * dt;
        marble.y += marble.vy * dt;
        marble.rot += (marble.vx * dt) / marble.r;

        const rampT = (marble.x - ramp.x1) / (ramp.x2 - ramp.x1);
        if (rampT >= -0.05 && rampT <= 1.05) {
          const rampY = ramp.y1 + Math.max(0, Math.min(1, rampT)) * (ramp.y2 - ramp.y1);
          if (marble.y + marble.r >= rampY - 2) {
            marble.y = rampY - marble.r;
            marble.state = "ramp";
            marble.vx = 240;
            miniAudio.playMarbleClink();
            spawnSparks(marble.x, rampY, "#f2b44c", 5);
          }
        }
      } else if (marble.state === "ramp") {
        const dx = ramp.x2 - ramp.x1;
        const dy = ramp.y2 - ramp.y1;
        const len = Math.hypot(dx, dy);
        marble.vx += 260 * dt;
        marble.x += (dx / len) * marble.vx * dt;
        marble.y += (dy / len) * marble.vx * dt;
        marble.rot += (marble.vx * dt) / marble.r;

        if (marble.y + marble.r >= WIN2.y) {
          marble.y = WIN2.y - marble.r;
          marble.state = "win2";
          marble.vx = 245;
          miniAudio.playMarbleClink();
        }
      } else if (marble.state === "win2") {
        marble.x += marble.vx * dt;
        marble.vx *= Math.pow(0.85, dt);
        marble.rot += (marble.vx * dt) / marble.r;

        const win2Group = dominoes
          .map((d, idx) => ({ d, idx }))
          .filter((o) => o.d.win === 2)
          .sort((a, b) => a.d.relX - b.d.relX);

        if (win2Group.length > 0) {
          const first = win2Group[0];
          if (
            Math.abs(first.d.angle) < 0.08 &&
            marble.x + marble.r >= dominoWorldX(first.d) - DOMINO_W * 0.5
          ) {
            knockDomino(first.idx, 1);
            marble.vx = -52;
            marble.state = "done";
          }
        }
      } else if (marble.state === "done") {
        marble.x += marble.vx * dt;
        marble.vx *= Math.pow(0.18, dt);
        marble.rot += (marble.vx * dt) / marble.r;
        if (marble.x < WIN2.x + 12) {
          marble.x = WIN2.x + 12;
          marble.vx = 0;
        }
      }

      if (bell.rung) {
        const accel = -46 * bell.angle - 3.2 * bell.omega;
        bell.omega += accel * dt;
        bell.angle += bell.omega * dt;
      }

      for (let i = particles.length - 1; i >= 0; i--) {
        const p = particles[i];
        p.life -= dt;
        if (p.life <= 0) {
          particles.splice(i, 1);
          continue;
        }
        p.vy += (p.confetti ? 320 : 420) * dt;
        p.x += p.vx * dt;
        p.y += p.vy * dt;
        if (p.confetti) {
          p.vx *= Math.pow(0.55, dt);
          p.rot += p.vrot * dt;
        }
      }
    }

    function drawWindow(ctx, win, draggable) {
      ctx.save();
      ctx.shadowColor = "rgba(0, 0, 0, 0.34)";
      ctx.shadowBlur = 22;
      ctx.shadowOffsetY = 9;
      ctx.beginPath();
      ctx.roundRect(win.x, win.y, win.w, win.h, 10);
      ctx.fillStyle = "#f7f6f2";
      ctx.fill();
      ctx.restore();

      ctx.save();
      ctx.beginPath();
      ctx.roundRect(win.x, win.y, win.w, win.h, 10);
      ctx.clip();

      ctx.fillStyle = draggable && draggingWin1 ? "#e3e1da" : "#eceae3";
      ctx.fillRect(win.x, win.y, win.w, 28);

      ctx.fillStyle = "rgba(26, 29, 35, 0.08)";
      ctx.fillRect(win.x, win.y + 28, win.w, 1);

      ["#ff5f57", "#febc2e", "#28c840"].forEach((c, idx) => {
        ctx.beginPath();
        ctx.arc(win.x + 15 + idx * 14, win.y + 14, 4.1, 0, Math.PI * 2);
        ctx.fillStyle = c;
        ctx.fill();
      });

      ctx.fillStyle = "#565b66";
      ctx.font = '500 11px -apple-system, BlinkMacSystemFont, "SF Pro Text", sans-serif';
      ctx.textAlign = "center";
      ctx.fillText(win.title, win.x + win.w * 0.5, win.y + 18);

      if (draggable) {
        // Subtle grip dots on right of titlebar to hint draggability
        ctx.fillStyle = "rgba(86, 91, 102, 0.35)";
        for (let r = 0; r < 2; r++) {
          for (let c = 0; c < 3; c++) {
            ctx.beginPath();
            ctx.arc(win.x + win.w - 26 + c * 5, win.y + 11.5 + r * 5, 1.1, 0, Math.PI * 2);
            ctx.fill();
          }
        }
      }

      // Minimal monochrome content skeleton
      ctx.fillStyle = "#e1dfd7";
      ctx.beginPath();
      ctx.roundRect(win.x + 20, win.y + 46, win.w * 0.44, 7, 3.5);
      ctx.fill();
      ctx.fillStyle = "#e9e7e0";
      ctx.beginPath();
      ctx.roundRect(win.x + 20, win.y + 63, win.w * 0.72, 7, 3.5);
      ctx.roundRect(win.x + 20, win.y + 80, win.w * 0.56, 7, 3.5);
      ctx.fill();

      ctx.restore();

      ctx.beginPath();
      ctx.roundRect(win.x + 0.5, win.y + 0.5, win.w - 1, win.h - 1, 10);
      ctx.strokeStyle = "rgba(255, 255, 255, 0.55)";
      ctx.lineWidth = 1;
      ctx.stroke();
    }

    function drawRamp(ctx) {
      const r = getRamp();
      ctx.save();
      ctx.strokeStyle = "rgba(148, 163, 184, 0.35)";
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.moveTo(r.x1 + 6, r.y1 + 5);
      ctx.lineTo(r.x1 + 6, WIN1.y + 56);
      ctx.moveTo(r.x2 - 8, r.y2 + 4);
      ctx.lineTo(r.x2 - 8, WIN2.y);
      ctx.stroke();

      ctx.strokeStyle = "#d68416";
      ctx.lineWidth = 6.5;
      ctx.lineCap = "round";
      ctx.beginPath();
      ctx.moveTo(r.x1, r.y1);
      ctx.lineTo(r.x2, r.y2);
      ctx.stroke();

      ctx.strokeStyle = "#f2b44c";
      ctx.lineWidth = 1.6;
      ctx.beginPath();
      ctx.moveTo(r.x1 + 1, r.y1 - 2);
      ctx.lineTo(r.x2 + 1, r.y2 - 2);
      ctx.stroke();
      ctx.restore();
    }

    function drawDominoAt(ctx, x, y, angle, variant, opts = {}) {
      ctx.save();
      const pivotOffsetX = angle >= 0 ? DOMINO_W * 0.5 : -DOMINO_W * 0.5;
      ctx.translate(x + pivotOffsetX, y);
      ctx.rotate(angle);

      const rx = -pivotOffsetX - DOMINO_W * 0.5;
      const ry = -DOMINO_H;

      if (opts.ghost) {
        ctx.globalAlpha = 0.42;
      } else {
        ctx.shadowColor = "rgba(0, 0, 0, 0.26)";
        ctx.shadowBlur = 7;
        ctx.shadowOffsetY = 3;
      }

      ctx.beginPath();
      ctx.roundRect(rx, ry, DOMINO_W, DOMINO_H, 3);
      ctx.fillStyle =
        variant === "amber" ? "#e39623" : variant === "heavy" ? "#4b5563" : "#f4efe4";
      ctx.fill();

      ctx.shadowColor = "transparent";
      ctx.strokeStyle = opts.hover
        ? "#f2b44c"
        : variant === "amber"
          ? "#b5710e"
          : variant === "heavy"
            ? "#2d3540"
            : "#cfc5b2";
      ctx.lineWidth = opts.hover ? 1.8 : 1;
      ctx.stroke();

      const pipColor = variant === "classic" ? "#2d3442" : "#fff8eb";
      ctx.strokeStyle =
        variant === "classic" ? "rgba(45,52,66,0.28)" : "rgba(255,255,255,0.42)";
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.moveTo(rx + 2, ry + DOMINO_H * 0.5);
      ctx.lineTo(rx + DOMINO_W - 2, ry + DOMINO_H * 0.5);
      ctx.stroke();

      ctx.fillStyle = pipColor;
      ctx.beginPath();
      ctx.arc(rx + DOMINO_W * 0.5, ry + DOMINO_H * 0.27, 1.45, 0, Math.PI * 2);
      ctx.arc(rx + DOMINO_W * 0.5, ry + DOMINO_H * 0.73, 1.45, 0, Math.PI * 2);
      ctx.fill();

      ctx.restore();
    }

    function drawMarble(ctx) {
      ctx.save();
      ctx.translate(marble.x, marble.y);
      ctx.shadowColor = "rgba(0, 0, 0, 0.28)";
      ctx.shadowBlur = 8;
      ctx.shadowOffsetY = 3;

      const grad = ctx.createRadialGradient(-3, -3, 1.5, 0, 0, marble.r);
      grad.addColorStop(0, "#dbeafe");
      grad.addColorStop(0.5, "#3b82f6");
      grad.addColorStop(1, "#1e3a8a");

      ctx.beginPath();
      ctx.arc(0, 0, marble.r, 0, Math.PI * 2);
      ctx.fillStyle = grad;
      ctx.fill();

      ctx.shadowColor = "transparent";
      ctx.rotate(marble.rot);
      ctx.fillStyle = "rgba(255, 255, 255, 0.6)";
      ctx.beginPath();
      ctx.arc(-2.4, -2.4, 2.1, 0, Math.PI * 2);
      ctx.fill();
      ctx.restore();
    }

    function drawGoalBell(ctx) {
      const bx = getBellX();
      ctx.save();
      ctx.strokeStyle = "#94a3b8";
      ctx.lineWidth = 2.4;
      ctx.lineCap = "round";
      ctx.beginPath();
      ctx.moveTo(bx + 10, WIN2.y);
      ctx.lineTo(bx + 10, WIN2.y - 40);
      ctx.lineTo(bx - 2, WIN2.y - 40);
      ctx.stroke();

      ctx.translate(bx - 2, WIN2.y - 38);
      ctx.rotate(bell.angle);

      ctx.fillStyle = bell.rung ? "#fbbf24" : "#e39623";
      ctx.strokeStyle = "#a6640c";
      ctx.lineWidth = 1.2;
      ctx.beginPath();
      ctx.moveTo(0, 0);
      ctx.bezierCurveTo(-10, 2, -11, 14, -13, 21);
      ctx.lineTo(13, 21);
      ctx.bezierCurveTo(11, 14, 10, 2, 0, 0);
      ctx.closePath();
      ctx.fill();
      ctx.stroke();

      ctx.beginPath();
      ctx.arc(0, 23, 3, 0, Math.PI * 2);
      ctx.fillStyle = "#a6640c";
      ctx.fill();
      ctx.restore();
    }

    function render() {
      ctx2d.save();
      ctx2d.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx2d.clearRect(0, 0, width, height);

      const scale = Math.min(width / VIRTUAL_W, height / VIRTUAL_H);
      const offsetX = (width - VIRTUAL_W * scale) * 0.5;
      const offsetY = (height - VIRTUAL_H * scale) * 0.5;
      ctx2d.translate(offsetX, offsetY);
      ctx2d.scale(scale, scale);

      drawWindow(ctx2d, WIN1, true);
      drawWindow(ctx2d, WIN2, false);
      drawRamp(ctx2d);
      drawGoalBell(ctx2d);

      // Ghost placement preview when hovering an empty ledge spot
      if (pointerV.inside) {
        const ghost = getGhostPlacement(pointerV.x, pointerV.y);
        if (ghost) {
          drawDominoAt(ctx2d, ghost.x, ghost.y, 0, selectedPiece, { ghost: true });
        }
      }

      dominoes.forEach((d, idx) => {
        drawDominoAt(ctx2d, dominoWorldX(d), dominoWorldY(d), d.angle, d.variant, {
          hover: idx === hoverDominoIdx,
        });
      });

      drawMarble(ctx2d);

      for (const p of particles) {
        const alpha = Math.max(0, Math.min(1, p.life / p.maxLife));
        ctx2d.save();
        ctx2d.globalAlpha = alpha;
        ctx2d.translate(p.x, p.y);
        if (p.confetti) {
          ctx2d.rotate(p.rot);
          ctx2d.fillStyle = p.color;
          ctx2d.fillRect(-p.size * 0.5, -p.size * 0.35, p.size, p.size * 0.65);
        } else {
          ctx2d.fillStyle = p.color;
          ctx2d.beginPath();
          ctx2d.arc(0, 0, p.size, 0, Math.PI * 2);
          ctx2d.fill();
        }
        ctx2d.restore();
      }

      ctx2d.restore();
    }

    function updateCursor() {
      if (draggingWin1) {
        canvas.style.cursor = "grabbing";
      } else if (pointerV.inside && isOverWin1Titlebar(pointerV.x, pointerV.y)) {
        canvas.style.cursor = "grab";
      } else if (hoverDominoIdx !== -1 || (pointerV.inside && getGhostPlacement(pointerV.x, pointerV.y))) {
        canvas.style.cursor = "pointer";
      } else {
        canvas.style.cursor = "default";
      }
    }

    canvas.addEventListener("pointerdown", (e) => {
      const pt = toVirtual(e.clientX, e.clientY);
      pointerV = { x: pt.x, y: pt.y, inside: true };
      if (isOverWin1Titlebar(pt.x, pt.y)) {
        draggingWin1 = true;
        dragMoved = false;
        dragOffsetX = pt.x - WIN1.x;
        lastDragX = WIN1.x;
        canvas.setPointerCapture(e.pointerId);
        updateCursor();
      }
    });

    canvas.addEventListener("pointermove", (e) => {
      const pt = toVirtual(e.clientX, e.clientY);
      pointerV = { x: pt.x, y: pt.y, inside: true };

      if (draggingWin1) {
        const targetX = Math.max(24, Math.min(108, pt.x - dragOffsetX));
        const deltaX = targetX - lastDragX;
        if (Math.abs(deltaX) > 0.5) dragMoved = true;
        WIN1.x = targetX;
        lastDragX = targetX;

        // Inertia mode: briskly dragging Window 1 left/right tips standing dominoes!
        if (motionMode === "inertia" && Math.abs(deltaX) > 5.5) {
          const dir = deltaX > 0 ? -1 : 1;
          dominoes.forEach((d, idx) => {
            if (d.win === 1 && Math.abs(d.angle) < 0.12) {
              knockDomino(idx, dir);
            }
          });
        }
        updateCursor();
        return;
      }

      hoverDominoIdx = findDominoAt(pt.x, pt.y);
      updateCursor();
    });

    canvas.addEventListener("pointerup", (e) => {
      if (draggingWin1) {
        draggingWin1 = false;
        try {
          canvas.releasePointerCapture(e.pointerId);
        } catch {
          // Ignore
        }
        updateCursor();
      }
    });

    canvas.addEventListener("pointerleave", () => {
      if (!draggingWin1) {
        pointerV.inside = false;
        hoverDominoIdx = -1;
        updateCursor();
      }
    });

    canvas.addEventListener("click", (e) => {
      if (dragMoved) {
        dragMoved = false;
        return;
      }
      const pt = toVirtual(e.clientX, e.clientY);
      const hitIdx = findDominoAt(pt.x, pt.y);

      if (hitIdx !== -1) {
        const hit = dominoes[hitIdx];
        if (Math.abs(hit.angle) > 0.15) {
          resetEntitiesOnly();
        }
        const dir = pt.x > dominoWorldX(hit) + 2 ? -1 : 1;
        knockDomino(hitIdx, dir);
        return;
      }

      const spot = getGhostPlacement(pt.x, pt.y);
      if (spot) {
        dominoes.push({
          win: spot.win,
          relX: spot.relX,
          angle: 0,
          omega: 0,
          variant: selectedPiece,
          hitNext: false,
          counted: false,
        });
        miniAudio.playPlace();
        spawnSparks(spot.x, spot.y - 6, "#f2b44c", 4);
        updateCounters();
      }
    });

    if (toppleBtn) toppleBtn.addEventListener("click", triggerTopple);
    if (replayBtn) replayBtn.addEventListener("click", resetEntitiesOnly);

    document.querySelectorAll(".swatch[data-piece]").forEach((btn) => {
      btn.addEventListener("click", () => {
        selectedPiece = btn.getAttribute("data-piece") || "classic";
        document.querySelectorAll(".swatch[data-piece]").forEach((b) => {
          const active = b === btn;
          b.classList.toggle("is-active", active);
          b.setAttribute("aria-pressed", String(active));
        });
      });
    });

    document.querySelectorAll(".seg-opt[data-motion]").forEach((btn) => {
      btn.addEventListener("click", () => {
        motionMode = btn.getAttribute("data-motion") || "inertia";
        document.querySelectorAll(".seg-opt[data-motion]").forEach((b) => {
          const active = b === btn;
          b.classList.toggle("is-active", active);
          b.setAttribute("aria-pressed", String(active));
        });
      });
    });

    document.querySelectorAll(".seg-opt[data-sound]").forEach((btn) => {
      btn.addEventListener("click", () => {
        miniAudio.mode = btn.getAttribute("data-sound") || "musical";
        document.querySelectorAll(".seg-opt[data-sound]").forEach((b) => {
          const active = b === btn;
          b.classList.toggle("is-active", active);
          b.setAttribute("aria-pressed", String(active));
        });
      });
    });

    // Keyboard shortcuts when playground is in view
    window.addEventListener("keydown", (e) => {
      const tag = document.activeElement && document.activeElement.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA" || e.metaKey || e.ctrlKey || e.altKey) return;
      const rect = canvas.getBoundingClientRect();
      const inView = rect.top < window.innerHeight * 0.9 && rect.bottom > window.innerHeight * 0.1;
      if (!inView) return;

      if (e.code === "Space") {
        e.preventDefault();
        triggerTopple();
      } else if (e.key === "r" || e.key === "R") {
        e.preventDefault();
        resetEntitiesOnly();
      }
    });

    let lastTime = performance.now();
    function loop(now) {
      const dt = Math.min(0.032, Math.max(0.001, (now - lastTime) / 1000));
      lastTime = now;
      stepPhysics(dt);
      render();
      requestAnimationFrame(loop);
    }

    buildDefaultCourse();
    resize();
    window.addEventListener("resize", resize);
    requestAnimationFrame(loop);
  }

  applyTranslations();
  hydrateLatestRelease();
})();
