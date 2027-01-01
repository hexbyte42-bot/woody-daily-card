// Behavioral test for cover/contain fit modes in app/src/bin/web.html.
import fs from 'node:fs';
import vm from 'node:vm';

const html = fs.readFileSync('app/src/bin/web.html', 'utf8');
const webJs = html.split('<script>\n')[1].split('</script>')[0];

function makeSandbox() {
  const elements = new Map();
  function el(id) {
    if (elements.has(id)) return elements.get(id);
    const listeners = {};
    const classes = new Set();
    const e = {
      id, value: id === 'zoom' ? '1' : '', textContent: '', style: {},
      dataset: {}, width: id === 'view' ? 552 : 0, height: id === 'view' ? 768 : 0,
      classList: { toggle(c, on) { if (on) classes.add(c); else classes.delete(c); }, contains(c) { return classes.has(c); } },
      addEventListener(ev, fn) { (listeners[ev] ||= []).push(fn); },
      setPointerCapture() {}, getBoundingClientRect() { return {width: 300}; },
      _listeners: listeners, _classes: classes,
    };
    elements.set(id, e);
    return e;
  }
  const finalDraws = [], fills = [];
  const wctx = {
    fillStyle: '', _trans: [0, 0], _scale: [1, 1],
    fillRect(x, y, w, h) { fills.push([this.fillStyle, x, y, w, h]); },
    save() {}, restore() {}, rotate() {}, putImageData() {},
    translate(x, y) { this._trans = [x, y]; },
    scale(x, y) { this._scale = [x, y]; },
    drawImage(im, x, y) {
      const [tx, ty] = this._trans, [sx, sy] = this._scale;
      finalDraws.push({left: tx + x * sx, top: ty + y * sy, width: im.width * sx, height: im.height * sy});
    },
    getImageData() { return {data: new Uint8ClampedArray(552 * 768 * 4).fill(255)}; },
  };
  const vctx = {drawImage() {}, putImageData() {}};
  const sb = {
    console, Float32Array, Float64Array, Uint8Array, Int32Array, Uint8ClampedArray,
    ImageData: class { constructor(w, h) { this.data = new Uint8ClampedArray(w * h * 4); } },
    setTimeout: () => 1, clearTimeout() {},
    document: {
      getElementById(id) {
        if (id === 'view') { const e = el(id); e.getContext = () => vctx; return e; }
        return el(id);
      },
      createElement(tag) {
        if (tag !== 'canvas') return {getContext: () => ({})};
        const isWork = wctx._usedAsWork !== true;
        if (isWork) wctx._usedAsWork = true;
        return {width: 0, height: 0, getContext: () => isWork ? wctx : ({drawImage() {}, imageSmoothingEnabled: true, imageSmoothingQuality: 'high'})};
      },
    },
    sessionStorage: {getItem() { return null; }, setItem() {}},
  };
  vm.createContext(sb);
  vm.runInContext(webJs, sb);
  return {sb, el, finalDraws, fills};
}

let failures = 0;
function check(cond, msg) { if (!cond) { console.error('FAIL:', msg); failures++; } else console.log('ok:', msg); }
const near = (a, b) => Math.abs(a - b) < 1e-6;

// Square 960x960 in cover vs contain.
{
  const {sb, el, finalDraws, fills} = makeSandbox();
  vm.runInContext('img={width:960,height:960}; render();', sb);
  const d0 = finalDraws.at(-1);
  check(near(d0.width, 768) && near(d0.height, 768), `cover square fills height 768 (got ${d0.width}x${d0.height})`);
  vm.runInContext("setFitMode('cover'); render();", sb);
  check(el('fit-cover')._classes.has('on') && !el('fit-contain')._classes.has('on'), 'cover button active in default cover mode');

  vm.runInContext("setFitMode('contain'); render();", sb);
  const dc = finalDraws.at(-1);
  check(near(dc.width, 552) && near(dc.height, 552), `contain square renders 552x552 (got ${dc.width}x${dc.height})`);
  check(near(dc.left, 0) && near(dc.top, 108), `contain square top/bottom margins 108px (top=${dc.top})`);
  check(el('fit-contain')._classes.has('on') && !el('fit-cover')._classes.has('on'), 'contain button active after click/set');
  check(fills.at(-1)[0] === '#fff' && fills.at(-1)[2] === 0 && fills.at(-1)[4] === 768, 'letterbox canvas pre-filled white');

  // Switching back to cover resets zoom/offset and recomputes cover geometry.
  vm.runInContext('zoom=2; ox=50; render();', sb);
  vm.runInContext("setFitMode('cover'); render();", sb);
  const db = finalDraws.at(-1);
  check(near(db.width, 768) && near(db.height, 768) && near(db.left, -108) && near(db.top, 0), 'switch back to cover resets zoom/offset');

  // Non-square landscape image 1200x600 in contain: fit width 552, height 276, margins 246.
  vm.runInContext("img={width:1200,height:600}; setFitMode('contain'); render();", sb);
  const dl = finalDraws.at(-1);
  check(near(dl.width, 552) && near(dl.height, 276) && near(dl.top, 246) && near(dl.left, 0), 'landscape 2:1 contain letterbox 552x276 centered');

  // File input keeps selected fit mode; reset restores cover.
  vm.runInContext("setFitMode('contain'); document.getElementById('reset').onclick();", sb);
  check(el('fit-cover')._classes.has('on') && !el('fit-contain')._classes.has('on'), 'reset restores default cover mode');
}

// Verify every dither output ImageData matches its 1-byte-per-pixel codes and PAL.
{
  const {sb} = makeSandbox();
  const res = vm.runInContext(`(() => {
    const src=new Float32Array(W*H*3);
    for(let i=0;i<W*H;i++){src[i*3]=(i*37)%256;src[i*3+1]=(i*91+40)%256;src[i*3+2]=(i*53+120)%256;}
    const out=[];
    for(const r of [ditherBrick(src,10), ditherBrick(src,8), ditherChromaMix(src), ditherHdiff(src)]){
      let ok=true;
      for(let i=0;i<W*H;i++){const c=r.codes[i],p=PAL[c];
        if(r.image.data[i*4]!==p[0]||r.image.data[i*4+1]!==p[1]||r.image.data[i*4+2]!==p[2]||r.image.data[i*4+3]!==255){ok=false;break;}}
      out.push(ok);
    }
    return out;
  })()`, sb);
  check(res.every(Boolean), 'all four dither modes write consistent image.data RGBA from codes');
}

if (failures) process.exit(1);
console.log('All web fit-mode behavioral checks passed.');
