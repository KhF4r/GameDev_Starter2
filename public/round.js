// public/round.js  [Farras F4]
// Mesin fase satu ronde: INTRO (kamera menyapu peta) -> FADE (obor menyala, layar meredup)
// -> PLAY (timer berjalan) -> WON / LOST (layar hasil).
// Modul ini tidak menyentuh DOM; ia hanya memanggil API engine WASM, jadi bisa diuji di Node.

export const PHASE = Object.freeze({
  IDLE: 'idle',
  INTRO: 'intro',
  FADE: 'fade',
  PLAY: 'play',
  WON: 'won',
  LOST: 'lost',
});

export const DEFAULTS = Object.freeze({
  PAN_OUT_MS: 7000,       // kamera menyapu dari titik awal ke sisi kanan peta
  PAN_HOLD_MS: 1500,      // berhenti sebentar di dekat pintu keluar
  PAN_BACK_MS: 2500,      // kamera kembali ke pemain
  FADE_MS: 3000,          // layar meredup sampai hanya radius obor yang terang
  PLAY_MS: 90000,         // waktu main (rute terpendek ±10 dtk jalan murni + puzzle)
  PAUSE_IN_PUZZLE: true,  // timer berhenti selama dialog puzzle jembatan terbuka
  // Titik singgah kamera sebagai pecahan rentang kamera [x, y] (0 = batas kiri/atas, 1 = batas kanan/bawah).
  // Default: dari titik awal -> kanan atas -> kanan bawah (pintu keluar), lalu kembali ke pemain.
  PAN_WAYPOINTS: [[1, 0], [1, 1]],
});

const clamp01 = (v) => Math.min(1, Math.max(0, v));
const smooth = (t) => {
  const k = clamp01(t);
  return k * k * (3 - 2 * k);
};
const MAX_DT_MS = 250; // tab yang lama tidak aktif tidak boleh menghabiskan waktu main

export class Round {
  constructor(engine, cfg = {}) {
    this.e = engine;
    this.cfg = { ...DEFAULTS, ...cfg };
    this.phase = PHASE.IDLE;
    this.phaseStart = 0;
    this.lastNow = 0;
    this.playElapsedMs = 0;
    this.fallBase = 0;
    this.path = [];
    this.pathLen = [];
    this.result = null; // { won, timeMs, falls }
  }

  /** Mulai ronde baru: pemain ke START, lalu intro panning. */
  start(now) {
    const e = this.e;
    e.reset_round();
    e.set_input(0);
    e.set_darkness(0);
    const home = [e.follow_camera_x(), e.follow_camera_y()];
    const maxX = e.camera_max_x();
    const maxY = e.camera_max_y();
    this.home = home;
    this.path = [home, ...this.cfg.PAN_WAYPOINTS.map(([fx, fy]) => [fx * maxX, fy * maxY])];
    this.pathLen = [0];
    for (let i = 1; i < this.path.length; i++) {
      const [x0, y0] = this.path[i - 1];
      const [x1, y1] = this.path[i];
      this.pathLen.push(this.pathLen[i - 1] + Math.hypot(x1 - x0, y1 - y0));
    }
    this.fallBase = e.get_fall_count();
    this.playElapsedMs = 0;
    this.result = null;
    this.phase = PHASE.INTRO;
    this.phaseStart = now;
    this.lastNow = now;
  }

  /** Lewati panning (spasi/klik). */
  skipIntro(now) {
    if (this.phase === PHASE.INTRO) this._toFade(now);
  }

  get introTotalMs() {
    return this.cfg.PAN_OUT_MS + this.cfg.PAN_HOLD_MS + this.cfg.PAN_BACK_MS;
  }

  get timeLeftMs() {
    return Math.max(0, this.cfg.PLAY_MS - this.playElapsedMs);
  }

  get fallsThisRound() {
    return this.e.get_fall_count() - this.fallBase;
  }

  /** Posisi kamera pada jarak s (0..1) di sepanjang lintasan. */
  _pathAt(s) {
    const total = this.pathLen[this.pathLen.length - 1];
    if (total === 0) return this.path[0];
    const d = clamp01(s) * total;
    for (let i = 1; i < this.path.length; i++) {
      if (d <= this.pathLen[i]) {
        const seg = this.pathLen[i] - this.pathLen[i - 1] || 1;
        const k = (d - this.pathLen[i - 1]) / seg;
        const [x0, y0] = this.path[i - 1];
        const [x1, y1] = this.path[i];
        return [x0 + (x1 - x0) * k, y0 + (y1 - y0) * k];
      }
    }
    return this.path[this.path.length - 1];
  }

  _toFade(now) {
    this.e.clear_camera();
    this.phase = PHASE.FADE;
    this.phaseStart = now;
  }

  _finish(now, won) {
    this.phase = won ? PHASE.WON : PHASE.LOST;
    this.result = { won, timeMs: this.playElapsedMs, falls: this.fallsThisRound };
    this.e.set_input(0);
    this.e.set_darkness(0); // layar hasil: peta terlihat jelas
    this.e.redraw();
    this.phaseStart = now;
  }

  /**
   * Dipanggil sekali per frame. mask = tombol arah yang sedang ditekan, puzzleOpen = dialog jembatan terbuka.
   * Mengembalikan fase saat ini.
   */
  tick(now, mask = 0, puzzleOpen = false) {
    const e = this.e;
    const dt = Math.min(MAX_DT_MS, Math.max(0, now - this.lastNow));
    this.lastNow = now;

    switch (this.phase) {
      case PHASE.INTRO: {
        const t = now - this.phaseStart;
        const { PAN_OUT_MS: out, PAN_HOLD_MS: hold, PAN_BACK_MS: back } = this.cfg;
        if (t >= out + hold + back) {
          this._toFade(now);
          e.set_input(0);
          e.set_darkness(0);
          e.redraw();
          break;
        }
        let pos;
        if (t < out) pos = this._pathAt(smooth(t / out));
        else if (t < out + hold) pos = this.path[this.path.length - 1];
        else {
          const [x0, y0] = this.path[this.path.length - 1];
          const [x1, y1] = this.home;
          const k = smooth((t - out - hold) / back);
          pos = [x0 + (x1 - x0) * k, y0 + (y1 - y0) * k];
        }
        e.set_input(0);
        e.set_darkness(0);
        e.set_camera(pos[0], pos[1]);
        e.redraw();
        break;
      }
      case PHASE.FADE: {
        const k = (now - this.phaseStart) / this.cfg.FADE_MS;
        e.set_input(0);
        e.set_darkness(smooth(k));
        e.redraw();
        if (k >= 1) {
          this.phase = PHASE.PLAY;
          this.playElapsedMs = 0;
          this.lastNow = now;
        }
        break;
      }
      case PHASE.PLAY: {
        if (!puzzleOpen) {
          e.set_input(mask);
          e.update();
        } else {
          e.set_input(0);
          e.redraw();
        }
        if (!(puzzleOpen && this.cfg.PAUSE_IN_PUZZLE)) this.playElapsedMs += dt;
        e.set_darkness(1);
        if (e.at_exit()) this._finish(now, true);
        else if (this.playElapsedMs >= this.cfg.PLAY_MS) this._finish(now, false);
        break;
      }
      case PHASE.WON:
      case PHASE.LOST:
        e.set_input(0);
        e.set_darkness(0);
        e.redraw();
        break;
      default:
        break;
    }
    return this.phase;
  }
}
