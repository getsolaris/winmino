import type { PlaceableKind } from "./types";

export class DominoAudio {
  private ctx: AudioContext | null = null;
  private noiseBuffer: AudioBuffer | null = null;
  private lastClackAt = 0;
  private lastBounceAt = 0;

  private ensureContext(): AudioContext | null {
    if (!this.ctx) {
      const AudioCtor = window.AudioContext;
      if (!AudioCtor) return null;
      this.ctx = new AudioCtor();
      this.noiseBuffer = this.buildNoiseBuffer(this.ctx);
    }
    if (this.ctx.state === "suspended") {
      this.ctx.resume().catch(() => {});
    }
    return this.ctx;
  }

  private buildNoiseBuffer(ctx: AudioContext): AudioBuffer {
    const length = Math.floor(ctx.sampleRate * 0.06);
    const buffer = ctx.createBuffer(1, length, ctx.sampleRate);
    const data = buffer.getChannelData(0);
    for (let i = 0; i < length; i++) {
      data[i] = (Math.random() * 2 - 1) * Math.exp(-i / (length * 0.22));
    }
    return buffer;
  }

  public playClack(kind: PlaceableKind, intensity: number, volume: number): void {
    if (!Number.isFinite(volume) || volume <= 0 || !Number.isFinite(intensity) || intensity <= 0) {
      return;
    }
    const nowMs = performance.now();
    if (kind === "trampoline") {
      if (nowMs - this.lastBounceAt < 45) return;
      this.lastBounceAt = nowMs;
      this.playTrampolineBoing(intensity, volume);
      return;
    }

    if (nowMs - this.lastClackAt < 18) return;
    this.lastClackAt = nowMs;

    const ctx = this.ensureContext();
    if (!ctx || !this.noiseBuffer) return;

    const gainLevel = Math.min(1, Math.max(0.04, intensity * volume * 0.45));
    const t = ctx.currentTime;
    const jitter = 0.92 + Math.random() * 0.16;

    if (kind === "marble") {
      this.playMarbleClink(ctx, t, gainLevel, jitter);
      return;
    }

    if (kind === "seesaw") {
      this.playSeesawThud(ctx, t, gainLevel, jitter);
      return;
    }

    const osc = ctx.createOscillator();
    const oscGain = ctx.createGain();
    let duration = 0.05;
    if (kind === "classic") {
      osc.type = "triangle";
      osc.frequency.setValueAtTime(760 * jitter, t);
      osc.frequency.exponentialRampToValueAtTime(320 * jitter, t + 0.045);
    } else if (kind === "heavy_steel") {
      osc.type = "sawtooth";
      osc.frequency.setValueAtTime(340 * jitter, t);
      osc.frequency.exponentialRampToValueAtTime(140 * jitter, t + 0.075);
      duration = 0.08;
    } else if (kind === "ramp") {
      osc.type = "triangle";
      osc.frequency.setValueAtTime(610 * jitter, t);
      osc.frequency.exponentialRampToValueAtTime(420 * jitter, t + 0.038);
      duration = 0.042;
    } else {
      osc.type = "sine";
      osc.frequency.setValueAtTime(1320 * jitter, t);
      osc.frequency.exponentialRampToValueAtTime(840 * jitter, t + 0.04);
    }

    oscGain.gain.setValueAtTime(gainLevel, t);
    oscGain.gain.exponentialRampToValueAtTime(0.0008, t + duration);
    osc.connect(oscGain);
    oscGain.connect(ctx.destination);
    osc.start(t);
    osc.stop(t + duration + 0.005);

    const noise = ctx.createBufferSource();
    noise.buffer = this.noiseBuffer;
    const filter = ctx.createBiquadFilter();
    filter.type = "bandpass";
    filter.frequency.value =
      kind === "heavy_steel"
        ? 1600
        : kind === "light_neon"
          ? 3200
          : kind === "ramp"
            ? 1850
            : 2200;
    filter.Q.value = 1.8;

    const nGain = ctx.createGain();
    nGain.gain.setValueAtTime(gainLevel * 0.7, t);
    nGain.gain.exponentialRampToValueAtTime(0.001, t + 0.035);

    noise.connect(filter);
    filter.connect(nGain);
    nGain.connect(ctx.destination);
    noise.start(t);
    noise.stop(t + 0.045);
  }

  private playMarbleClink(
    ctx: AudioContext,
    t: number,
    gainLevel: number,
    jitter: number
  ): void {
    const osc1 = ctx.createOscillator();
    const osc2 = ctx.createOscillator();
    const g1 = ctx.createGain();
    const g2 = ctx.createGain();

    osc1.type = "sine";
    osc1.frequency.setValueAtTime(1960 * jitter, t);
    osc1.frequency.exponentialRampToValueAtTime(1580 * jitter, t + 0.065);
    g1.gain.setValueAtTime(gainLevel * 0.75, t);
    g1.gain.exponentialRampToValueAtTime(0.0008, t + 0.07);

    osc2.type = "sine";
    osc2.frequency.setValueAtTime(3180 * jitter, t);
    osc2.frequency.exponentialRampToValueAtTime(2740 * jitter, t + 0.045);
    g2.gain.setValueAtTime(gainLevel * 0.42, t);
    g2.gain.exponentialRampToValueAtTime(0.0008, t + 0.05);

    osc1.connect(g1);
    g1.connect(ctx.destination);
    osc2.connect(g2);
    g2.connect(ctx.destination);

    osc1.start(t);
    osc2.start(t);
    osc1.stop(t + 0.075);
    osc2.stop(t + 0.055);

    if (this.noiseBuffer) {
      const noise = ctx.createBufferSource();
      noise.buffer = this.noiseBuffer;
      const filter = ctx.createBiquadFilter();
      filter.type = "bandpass";
      filter.frequency.value = 4200;
      filter.Q.value = 3.0;

      const nGain = ctx.createGain();
      nGain.gain.setValueAtTime(gainLevel * 0.45, t);
      nGain.gain.exponentialRampToValueAtTime(0.001, t + 0.022);

      noise.connect(filter);
      filter.connect(nGain);
      nGain.connect(ctx.destination);
      noise.start(t);
      noise.stop(t + 0.03);
    }
  }

  private playTrampolineBoing(intensity: number, volume: number): void {
    if (!Number.isFinite(volume) || volume <= 0) return;
    const ctx = this.ensureContext();
    if (!ctx) return;

    const t = ctx.currentTime;
    const gainLevel = Math.min(0.85, Math.max(0.08, intensity * volume * 0.42));
    const jitter = 0.96 + Math.random() * 0.08;

    const osc = ctx.createOscillator();
    const overtone = ctx.createOscillator();
    const gain = ctx.createGain();
    const overGain = ctx.createGain();

    osc.type = "sine";
    osc.frequency.setValueAtTime(185 * jitter, t);
    osc.frequency.exponentialRampToValueAtTime(520 * jitter, t + 0.07);
    osc.frequency.exponentialRampToValueAtTime(310 * jitter, t + 0.17);

    overtone.type = "triangle";
    overtone.frequency.setValueAtTime(370 * jitter, t);
    overtone.frequency.exponentialRampToValueAtTime(790 * jitter, t + 0.065);
    overtone.frequency.exponentialRampToValueAtTime(480 * jitter, t + 0.14);

    gain.gain.setValueAtTime(gainLevel, t);
    gain.gain.exponentialRampToValueAtTime(0.001, t + 0.18);

    overGain.gain.setValueAtTime(gainLevel * 0.3, t);
    overGain.gain.exponentialRampToValueAtTime(0.001, t + 0.145);

    osc.connect(gain);
    gain.connect(ctx.destination);
    overtone.connect(overGain);
    overGain.connect(ctx.destination);

    osc.start(t);
    overtone.start(t);
    osc.stop(t + 0.19);
    overtone.stop(t + 0.155);
  }

  private playSeesawThud(
    ctx: AudioContext,
    t: number,
    gainLevel: number,
    jitter: number
  ): void {
    const osc = ctx.createOscillator();
    const oscGain = ctx.createGain();

    osc.type = "triangle";
    osc.frequency.setValueAtTime(380 * jitter, t);
    osc.frequency.exponentialRampToValueAtTime(135 * jitter, t + 0.085);

    oscGain.gain.setValueAtTime(gainLevel * 0.9, t);
    oscGain.gain.exponentialRampToValueAtTime(0.0008, t + 0.09);

    osc.connect(oscGain);
    oscGain.connect(ctx.destination);
    osc.start(t);
    osc.stop(t + 0.095);

    if (this.noiseBuffer) {
      const noise = ctx.createBufferSource();
      noise.buffer = this.noiseBuffer;
      const filter = ctx.createBiquadFilter();
      filter.type = "bandpass";
      filter.frequency.value = 950;
      filter.Q.value = 1.4;

      const nGain = ctx.createGain();
      nGain.gain.setValueAtTime(gainLevel * 0.65, t);
      nGain.gain.exponentialRampToValueAtTime(0.001, t + 0.045);

      noise.connect(filter);
      filter.connect(nGain);
      nGain.connect(ctx.destination);
      noise.start(t);
      noise.stop(t + 0.05);
    }
  }

  public playPlace(kind: PlaceableKind, volume: number): void {
    if (!Number.isFinite(volume) || volume <= 0) return;
    const ctx = this.ensureContext();
    if (!ctx) return;

    const t = ctx.currentTime;
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();

    const baseFreq =
      kind === "heavy_steel"
        ? 260
        : kind === "light_neon"
          ? 680
          : kind === "marble"
            ? 1120
            : kind === "trampoline"
              ? 360
              : kind === "seesaw"
                ? 310
                : kind === "ramp"
                  ? 420
                  : 480;

    osc.type = kind === "marble" || kind === "trampoline" ? "sine" : "triangle";
    osc.frequency.setValueAtTime(baseFreq, t);
    if (kind === "trampoline") {
      osc.frequency.exponentialRampToValueAtTime(baseFreq * 1.45, t + 0.055);
    } else {
      osc.frequency.exponentialRampToValueAtTime(baseFreq * 0.68, t + 0.042);
    }

    gain.gain.setValueAtTime(Math.max(0.03, volume * 0.18), t);
    gain.gain.exponentialRampToValueAtTime(0.001, t + 0.055);

    osc.connect(gain);
    gain.connect(ctx.destination);
    osc.start(t);
    osc.stop(t + 0.06);
  }
}
