// tools/round.test.mjs  -  uji logika fase ronde tanpa browser.
// Jalankan:  node tools/round.test.mjs
import assert from 'node:assert/strict';
import { Round, PHASE, DEFAULTS } from '../public/round.js';

class MockEngine {
  constructor() {
    this.maxX = 144;
    this.maxY = 96;
    this.home = [0, 40];
    this.reset();
  }
  reset() {
    this.camera = null;
    this.cameraHistory = [];
    this.darkness = 0;
    this.darknessHistory = [];
    this.updates = 0;
    this.redraws = 0;
    this.mask = 0;
    this.falls = 0;
    this.exit = false;
    this.clearedCamera = 0;
    this.resets = 0;
  }
  reset_round() { this.resets++; this.camera = null; }
  set_input(m) { this.mask = m; }
  set_darkness(d) { this.darkness = d; this.darknessHistory.push(d); }
  follow_camera_x() { return this.home[0]; }
  follow_camera_y() { return this.home[1]; }
  camera_max_x() { return this.maxX; }
  camera_max_y() { return this.maxY; }
  set_camera(x, y) { this.camera = [x, y]; this.cameraHistory.push([x, y]); }
  clear_camera() { this.camera = null; this.clearedCamera++; }
  redraw() { this.redraws++; }
  update() { this.updates++; }
  get_fall_count() { return this.falls; }
  at_exit() { return this.exit; }
}

const STEP = 16;
function run(round, from, to, mask = 0, puzzle = false) {
  let t = from;
  while (t < to) { round.tick(t, mask, puzzle); t += STEP; }
  return t;
}
let passed = 0;
function test(name, fn) {
  fn();
  passed++;
  console.log('ok  -', name);
}

test('intro: kamera menyapu kiri -> kanan -> pintu keluar -> kembali, tanpa menggerakkan pemain', () => {
  const e = new MockEngine();
  const r = new Round(e);
  r.start(0);
  assert.equal(r.phase, PHASE.INTRO);
  assert.equal(e.resets, 1);
  const { PAN_OUT_MS: out, PAN_HOLD_MS: hold } = DEFAULTS;
  run(r, 0, out - 1);
  assert.equal(e.updates, 0, 'pemain tidak boleh bergerak saat intro');
  for (const [x, y] of e.cameraHistory) {
    assert.ok(x >= 0 && x <= e.maxX && y >= 0 && y <= e.maxY, 'kamera di dalam batas');
  }
  // x tidak pernah mundur selama fase menyapu (kiri -> kanan)
  for (let i = 1; i < e.cameraHistory.length; i++) {
    assert.ok(e.cameraHistory[i][0] >= e.cameraHistory[i - 1][0] - 1e-9);
  }
  const first = e.cameraHistory[0];
  assert.ok(Math.abs(first[0] - e.home[0]) < 2 && Math.abs(first[1] - e.home[1]) < 2, 'mulai di titik awal pemain');
  run(r, out - 1, out + hold - 1);
  const held = e.camera;
  assert.ok(Math.abs(held[0] - e.maxX) < 1e-6 && Math.abs(held[1] - e.maxY) < 1e-6, 'berhenti di sisi kanan-bawah');
  assert.equal(e.darkness, 0, 'tidak gelap saat intro');
});

test('setelah intro: kamera kembali mengikuti pemain lalu layar meredup bertahap sampai 1', () => {
  const e = new MockEngine();
  const r = new Round(e);
  r.start(0);
  const t = run(r, 0, r.introTotalMs + 200);
  assert.equal(r.phase, PHASE.FADE);
  assert.equal(e.camera, null, 'override kamera dihapus');
  e.darknessHistory.length = 0;
  run(r, t, t + DEFAULTS.FADE_MS + 100);
  const h = e.darknessHistory;
  for (let i = 1; i < h.length; i++) assert.ok(h[i] >= h[i - 1] - 1e-9, 'gelap tidak pernah berkurang');
  assert.ok(h.every((d) => d >= 0 && d <= 1));
  assert.equal(r.phase, PHASE.PLAY);
  assert.equal(e.darkness, 1);
});

test('skipIntro melompat ke fade', () => {
  const e = new MockEngine();
  const r = new Round(e);
  r.start(0);
  r.tick(100);
  r.skipIntro(120);
  assert.equal(r.phase, PHASE.FADE);
  assert.equal(e.camera, null);
});

function toPlay(e, cfg) {
  const r = new Round(e, cfg);
  r.start(0);
  const t = run(r, 0, r.introTotalMs + DEFAULTS.FADE_MS + 400);
  assert.equal(r.phase, PHASE.PLAY);
  return { r, t };
}

test('play: engine.update dipanggil tiap frame dengan tombol yang ditekan, timer berkurang', () => {
  const e = new MockEngine();
  const { r, t } = toPlay(e);
  e.updates = 0;
  const before = r.timeLeftMs;
  run(r, t, t + 2000, 8);
  assert.ok(e.updates > 100);
  assert.equal(e.mask, 8);
  assert.ok(before - r.timeLeftMs > 1800 && before - r.timeLeftMs < 2200);
});

test('menang: menyentuh pintu keluar menghentikan ronde dan mencatat waktu serta jumlah jatuh ronde ini', () => {
  const e = new MockEngine();
  e.falls = 5; // jatuh dari sesi sebelumnya tidak dihitung
  const { r, t } = toPlay(e);
  const base = r.playElapsedMs; // waktu main yang sudah berjalan sebelum pengukuran
  e.falls = 7;
  run(r, t, t + 3000);
  e.exit = true;
  run(r, t + 3000, t + 3100);
  assert.equal(r.phase, PHASE.WON);
  assert.equal(r.result.won, true);
  assert.equal(r.result.falls, 2);
  const used = r.result.timeMs - base;
  assert.ok(used > 2900 && used < 3300, `waktu terpakai ${used}`);
  assert.equal(e.darkness, 0, 'layar hasil terang');
  const upd = e.updates;
  run(r, t + 3100, t + 4000);
  assert.equal(e.updates, upd, 'tidak ada update setelah selesai');
});

test('kalah: waktu habis', () => {
  const e = new MockEngine();
  const { r, t } = toPlay(e, { PLAY_MS: 5000 });
  run(r, t, t + 5400);
  assert.equal(r.phase, PHASE.LOST);
  assert.equal(r.result.won, false);
  assert.equal(r.timeLeftMs, 0);
});

test('timer berhenti saat dialog puzzle terbuka (PAUSE_IN_PUZZLE), dan jalan terus jika dimatikan', () => {
  for (const [pause, expectStopped] of [[true, true], [false, false]]) {
    const e = new MockEngine();
    const { r, t } = toPlay(e, { PAUSE_IN_PUZZLE: pause });
    const before = r.timeLeftMs;
    e.updates = 0;
    run(r, t, t + 3000, 0, true);
    assert.equal(e.updates, 0, 'pemain tidak bergerak saat dialog terbuka');
    if (expectStopped) assert.equal(r.timeLeftMs, before);
    else assert.ok(before - r.timeLeftMs > 2800);
  }
});

test('lonjakan waktu (tab tidak aktif) dibatasi 250 ms per frame', () => {
  const e = new MockEngine();
  const { r, t } = toPlay(e);
  const before = r.timeLeftMs;
  r.tick(t + 60000, 0, false);
  assert.ok(before - r.timeLeftMs <= 250 + 1e-9);
});

test('start lagi (Main lagi) mengulang dari intro dan mereset jumlah jatuh ronde', () => {
  const e = new MockEngine();
  const { r, t } = toPlay(e);
  e.exit = true;
  e.falls = 3;
  run(r, t, t + 100);
  assert.equal(r.phase, PHASE.WON);
  e.exit = false;
  r.start(t + 200);
  assert.equal(r.phase, PHASE.INTRO);
  assert.equal(e.resets, 2);
  assert.equal(r.fallsThisRound, 0);
  assert.equal(r.playElapsedMs, 0);
});

console.log(`\n${passed} uji lulus`);
