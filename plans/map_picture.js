// How a picture of boxes and arrows is drawn, for the two pages that show one: `code_map.html` and `card_paths.html`.
// Each page's script puts this file where the page says `__MAP_PICTURE__`. A picture here is
// `{boxes: [{x, y}], width, box_w, box_h}`, and an arrow is the places of its two boxes in that list.

function svg(tag, attrs, text) {
  const e = document.createElementNS("http://www.w3.org/2000/svg", tag);
  for (const [k, v] of Object.entries(attrs || {})) e.setAttribute(k, v);
  if (text != null) e.textContent = text;
  return e;
}
// The arrowheads an svg's arrows name as `url(#head-NAME)`, from [name, color] pairs.
function arrowHeads(colors) {
  const defs = svg("defs");
  for (const [name, color] of colors) {
    const marker = svg("marker", {id: "head-" + name, viewBox: "0 0 10 10", refX: 8, refY: 5, markerWidth: 9, markerHeight: 9, markerUnits: "userSpaceOnUse", orient: "auto"});
    marker.append(svg("path", {d: "M0,1 L9,5 L0,9 z", fill: color}));
    defs.append(marker);
  }
  return defs;
}
// Where the arrow from box `a` to box `b` leaves and arrives, and the boxes of the rows it crosses. `twoWay` says
// whether another arrow runs the other way.
function arrowEnds(picture, a, b, twoWay) {
  const {boxes, box_w: W} = picture, from = boxes[a], to = boxes[b];
  const ax = from.x + W / 2, bx = to.x + W / 2, lean = Math.max(-W / 2 + 16, Math.min(W / 2 - 16, (bx - ax) * 0.14));
  // Two boxes that use each other get two arrows side by side; on one line the second would hide the first.
  const side = twoWay ? (a < b ? 16 : -16) : 0;
  return {from, to, x1: ax + lean + side, x2: bx - lean + side, between: boxes.filter(m => m.y > Math.min(from.y, to.y) && m.y < Math.max(from.y, to.y))};
}
// The lane an arrow that crosses rows runs down: one no box of those rows stands in, so that it is not read as
// entering one. Null for an arrow that crosses no row.
function arrowLane(picture, a, b, twoWay) {
  const {width, box_w: W} = picture, {x1, x2, between} = arrowEnds(picture, a, b, twoWay);
  if (!between.length) return null;
  let lane = (x1 + x2) / 2, best = Infinity;
  for (let x = 14; x <= width - 14; x += 6) {
    const blocked = between.filter(m => x > m.x - 12 && x < m.x + W + 12).length;
    const cost = blocked * 1e5 + Math.abs(x - x1) + Math.abs(x - x2);
    if (cost < best) { best = cost; lane = x; }
  }
  return lane;
}
// The path of the arrow from box `a` to box `b`. Without `lane`, an arrow that crosses rows runs down the lane it
// would choose, moved a little so that two arrows with one choice do not hide each other.
function arrowPath(picture, a, b, twoWay, lane) {
  const {box_h: H} = picture, {from, to, x1, x2, between} = arrowEnds(picture, a, b, twoWay);
  if (from.y === to.y) { const dip = from.y + H + 26; return `M${x1},${from.y + H} C${x1},${dip} ${x2},${dip} ${x2},${to.y + H + 5}`; }
  const down = to.y > from.y, y1 = down ? from.y + H : from.y, y2 = down ? to.y - 5 : to.y + H + 5, mid = (y1 + y2) / 2;
  if (!between.length) return `M${x1},${y1} C${x1},${mid} ${x2},${mid} ${x2},${y2}`;
  lane ??= arrowLane(picture, a, b, twoWay) + ((a * 7 + b * 13) % 5 - 2) * 2.5;
  const first = Math.min(...between.map(m => m.y)) - 10, last = Math.max(...between.map(m => m.y)) + H + 10;
  const [enter, leave] = down ? [first, last] : [last, first];
  return `M${x1},${y1} C${x1},${(y1 + enter) / 2} ${lane},${(y1 + enter) / 2} ${lane},${enter} L${lane},${leave} C${lane},${(leave + y2) / 2} ${x2},${(leave + y2) / 2} ${x2},${y2}`;
}
// Where an arrow's count may sit: points along it, nearest its tail first, where the arrows of one box are still apart
// and the count is of what leaves that box.
function countSpots(line) {
  const length = line.getTotalLength();
  return [...[16, 28, 40, 52].filter(d => d < length * 0.45), ...[0.45, 0.55, 0.65, 0.75].map(f => length * f)].map(d => line.getPointAtLength(d));
}
// The boxes of a picture as places a count must not cover.
const boxFrames = ({boxes, box_w, box_h}) => boxes.map(b => [b.x - 2, b.y - 2, b.x + box_w + 2, b.y + box_h + 2]);
// The first of `spots` where a count `wide` across covers none of `frames` and none of `taken`, and takes it; null for none.
function freeSpot(spots, wide, frames, taken) {
  const overlaps = (a, b) => a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];
  for (const p of spots) {
    const box = [p.x - wide / 2, p.y - 7, p.x + wide / 2, p.y + 7];
    if (frames.some(f => overlaps(box, f)) || taken.some(t => overlaps(box, t))) continue;
    taken.push(box);
    return p;
  }
  return null;
}
