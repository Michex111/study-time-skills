/* Study Time pages: tabs, filters, sortable tables, theme toggle, heatmap and
   score-trend charts drawn as inline SVG. No libraries, no network calls
   (except /data.json in `study-time serve` mode, on 127.0.0.1). */
(function () {
  "use strict";
  var data = JSON.parse(document.getElementById("st-data").textContent);
  var body = document.body;
  var tip = document.querySelector(".tooltip");
  var NS = "http://www.w3.org/2000/svg";
  var DAY = 86400000;

  // ---------- theme (remembered in browser storage when allowed) ----------
  function storeGet(k) { try { return window.localStorage.getItem(k); } catch (e) { return null; } }
  function storeSet(k, v) { try { window.localStorage.setItem(k, v); } catch (e) { /* storage blocked */ } }
  var saved = storeGet("study-time-theme");
  if (saved === "dark" || saved === "light") document.documentElement.setAttribute("data-theme", saved);
  var toggle = document.querySelector(".theme-toggle");
  if (toggle) toggle.addEventListener("click", function () {
    var cur = document.documentElement.getAttribute("data-theme") ||
      (window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light");
    var next = cur === "dark" ? "light" : "dark";
    document.documentElement.setAttribute("data-theme", next);
    storeSet("study-time-theme", next);
  });

  // ---------- helpers ----------
  function el(name, attrs, parent) {
    var n = document.createElementNS(NS, name);
    for (var k in attrs) {
      var v = attrs[k];
      // CSS variables only resolve in style, not in SVG presentation attributes.
      if ((k === "fill" || k === "stroke") && String(v).indexOf("var(") === 0) n.style.setProperty(k, v);
      else n.setAttribute(k, v);
    }
    if (parent) parent.appendChild(n);
    return n;
  }
  function esc(s) { return String(s == null ? "" : s).replace(/[&<>"]/g, function (c) { return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]; }); }
  function showTip(html, x, y) {
    tip.innerHTML = html; tip.hidden = false;
    var r = tip.getBoundingClientRect();
    var left = Math.min(window.innerWidth - r.width - 8, Math.max(8, x + 12));
    var top = y - r.height - 12 < 8 ? y + 16 : y - r.height - 12;
    tip.style.left = left + "px"; tip.style.top = top + "px";
  }
  function hideTip() { tip.hidden = true; }
  function parseDay(s) { var p = s.split("-"); return new Date(+p[0], +p[1] - 1, +p[2]); }
  function fmtDay(d) { return d.toLocaleDateString(undefined, { weekday: "short", year: "numeric", month: "short", day: "numeric" }); }
  var KIND = { quiz: ["quiz", "quizzes"], test: ["test", "tests"], hone: ["hone-skills set", "hone-skills sets"],
    lesson_summary: ["lesson summary", "lesson summaries"], summarise: ["summary", "summaries"],
    course_summary: ["course summary", "course summaries"], breakdown: ["breakdown", "breakdowns"],
    answer: ["answer", "answers"], plan_lesson: ["lesson planned", "lessons planned"],
    flashcards_export: ["flashcard export", "flashcard exports"], dashboard: ["dashboard view", "dashboard views"],
    prep: ["folder prep", "folder preps"], web_research: ["web research", "web research"] };
  function kindText(kinds) {
    var parts = [];
    Object.keys(kinds || {}).forEach(function (k) { var n = kinds[k]; var w = KIND[k] || [k, k]; parts.push(n + " " + (n === 1 ? w[0] : w[1])); });
    return parts.join(", ");
  }
  function courseTitle(id) {
    for (var i = 0; i < data.courses.length; i++) if (data.courses[i].course_id === id) return data.courses[i].summary.title;
    return id;
  }
  function courseSlot(id) {
    for (var i = 0; i < data.courses.length; i++) if (data.courses[i].course_id === id) return data.courses[i].slot;
    return 1;
  }

  // ---------- filters ----------
  var fCourse, fRange, fKind, fYear;
  function filters() {
    var days = fRange ? +fRange.value : 0;
    return { course: fCourse ? fCourse.value : (data.focus_course || ""), since: days ? Date.parse(data.generated_at) - days * DAY : 0 };
  }

  // ---------- heatmap ----------
  function heatData(f) {
    if (fYear && fYear.value && data.heatmaps_by_year[fYear.value]) return data.heatmaps_by_year[fYear.value];
    if (!f.course) return data.heatmap;
    // One course: count its activities from the feed, levels from that course's own quantiles.
    var by = {};
    data.feed.forEach(function (a) {
      if (a.course_id !== f.course) return;
      var d = new Date(Date.parse(a.finished_at));
      var key = d.getFullYear() + "-" + ("0" + (d.getMonth() + 1)).slice(-2) + "-" + ("0" + d.getDate()).slice(-2);
      (by[key] = by[key] || {})[a.kind] = ((by[key] || {})[a.kind] || 0) + 1;
    });
    var counts = Object.keys(by).map(function (k) { var n = 0; for (var x in by[k]) n += by[k][x]; return n; }).sort(function (a, b) { return a - b; });
    function q(p) { return counts.length ? counts[Math.round(p * (counts.length - 1))] : 0; }
    var th = [q(0.25), q(0.5), q(0.75)];
    var total = 0;
    var days = data.heatmap.days.map(function (d) {
      var kinds = by[d.date] || {}; var n = 0; for (var x in kinds) n += kinds[x]; total += n;
      var level = n === 0 ? 0 : n <= th[0] ? 1 : n <= th[1] ? 2 : n <= th[2] ? 3 : 4;
      return { date: d.date, count: n, level: level, kinds: kinds };
    });
    return { start: data.heatmap.start, end: data.heatmap.end, days: days, total: total };
  }
  function drawHeatmap() {
    var host = document.getElementById("heatmap");
    if (!host) return;
    var h = heatData(filters());
    var title = document.getElementById("heat-title");
    if (title) title.textContent = h.total + " activit" + (h.total === 1 ? "y" : "ies") + (fYear && fYear.value ? " in " + fYear.value : " in the last year");
    var cell = 11, gap = 3, left = 28, top = 18;
    var first = parseDay(h.days[0].date);
    var offset = first.getDay();
    var weeks = Math.ceil((h.days.length + offset) / 7);
    var w = left + weeks * (cell + gap), hgt = top + 7 * (cell + gap);
    host.innerHTML = "";
    var svg = el("svg", { width: w, height: hgt, viewBox: "0 0 " + w + " " + hgt, role: "img", "aria-label": h.total + " activities, one square per day" }, host);
    ["Mon", "Wed", "Fri"].forEach(function (lbl, i) {
      var t = el("text", { x: 0, y: top + (2 * i + 1) * (cell + gap) + cell - 2, "font-size": 10, fill: "var(--text-secondary)" }, svg);
      t.textContent = lbl;
    });
    var lastMonth = -1;
    h.days.forEach(function (d, i) {
      var idx = i + offset, col = Math.floor(idx / 7), row = idx % 7;
      var day = parseDay(d.date);
      if (row === 0 || i === 0) {
        if (day.getMonth() !== lastMonth && (day.getDate() <= 7 || i === 0)) {
          lastMonth = day.getMonth();
          // A part month at the start gets no label, so it cannot collide with the next one.
          if (i === 0 && day.getDate() > 14) { drawCell(); return; }
          var mt = el("text", { x: left + col * (cell + gap), y: 10, "font-size": 10, fill: "var(--text-secondary)" }, svg);
          mt.textContent = day.toLocaleDateString(undefined, { month: "short" });
        }
      }
      drawCell();
      function drawCell() {
      var r = el("rect", { x: left + col * (cell + gap), y: top + row * (cell + gap), width: cell, height: cell, rx: 2, fill: "var(--lvl" + d.level + ")",
        "class": "hit", tabindex: "-1", "data-date": d.date, "data-count": d.count, "data-level": d.level }, svg);
      function enter(ev) {
        var what = d.count ? "<b>" + d.count + " activit" + (d.count === 1 ? "y" : "ies") + "</b><br>" + esc(kindText(d.kinds)) : "<b>No activity</b>";
        var x = ev.clientX, y = ev.clientY;
        if (x === undefined) { var b = r.getBoundingClientRect(); x = b.left; y = b.top; }
        showTip(what + "<br><span class='muted'>" + esc(fmtDay(day)) + "</span>", x, y);
      }
      r.addEventListener("mousemove", enter);
      r.addEventListener("focus", enter);
      r.addEventListener("mouseleave", hideTip);
      r.addEventListener("blur", hideTip);
      }
    });
  }

  function scrollHeatmapToEnd() {
    var host = document.getElementById("heatmap");
    if (host) host.scrollLeft = host.scrollWidth;
  }

  // ---------- score trend (one 2px line per course, crosshair + tooltip) ----------
  function drawTrend() {
    var host = document.getElementById("trend");
    if (!host || host.offsetParent === null) return;
    var f = filters();
    var pts = data.scores.filter(function (p) { return (!f.course || p.course_id === f.course) && (!f.since || Date.parse(p.at) >= f.since); });
    host.innerHTML = "";
    var legend = document.getElementById("trend-legend");
    if (legend) legend.innerHTML = "";
    if (!pts.length) { host.innerHTML = "<p class='muted'>No quiz or test scores yet.</p>"; return; }
    var W = Math.max(280, host.clientWidth), H = 220, m = { l: 36, r: 12, t: 10, b: 24 };
    var t0 = Date.parse(pts[0].at), t1 = Date.parse(pts[pts.length - 1].at);
    if (t1 - t0 < DAY) { t0 -= DAY; t1 += DAY; }
    function X(t) { return m.l + (t - t0) / (t1 - t0) * (W - m.l - m.r); }
    function Y(v) { return m.t + (1 - v / 100) * (H - m.t - m.b); }
    var svg = el("svg", { viewBox: "0 0 " + W + " " + H, role: "img", "aria-label": "Score percent over time by course" }, host);
    [0, 25, 50, 75, 100].forEach(function (v) {
      el("line", { x1: m.l, x2: W - m.r, y1: Y(v), y2: Y(v), stroke: v === 0 ? "var(--axis)" : "var(--grid)", "stroke-width": 1 }, svg);
      var t = el("text", { x: m.l - 6, y: Y(v) + 4, "text-anchor": "end", "font-size": 10, fill: "var(--text-secondary)", style: "font-variant-numeric: tabular-nums" }, svg);
      t.textContent = v + "%";
    });
    [t0, (t0 + t1) / 2, t1].forEach(function (t, i) {
      var tx = el("text", { x: X(t), y: H - 6, "text-anchor": ["start", "middle", "end"][i], "font-size": 10, fill: "var(--text-secondary)" }, svg);
      tx.textContent = new Date(t).toLocaleDateString(undefined, { month: "short", day: "numeric" });
    });
    var series = {};
    pts.forEach(function (p) { (series[p.course_id] = series[p.course_id] || []).push(p); });
    var ids = Object.keys(series).sort(function (a, b) { return courseSlot(a) - courseSlot(b); });
    ids.forEach(function (id) {
      var color = "var(--series-" + courseSlot(id) + ")";
      var d = series[id].map(function (p, i) { return (i ? "L" : "M") + X(Date.parse(p.at)).toFixed(1) + " " + Y(p.percent).toFixed(1); }).join(" ");
      el("path", { d: d, fill: "none", stroke: color, "stroke-width": 2, "stroke-linejoin": "round", "stroke-linecap": "round" }, svg);
      series[id].forEach(function (p) {
        el("circle", { cx: X(Date.parse(p.at)), cy: Y(p.percent), r: 4, fill: color, stroke: "var(--surface-1)", "stroke-width": 2 }, svg);
      });
      if (legend && ids.length > 1) {
        var s = document.createElement("span");
        s.innerHTML = "<i style='background:" + color + "'></i>" + esc(courseTitle(id));
        legend.appendChild(s);
      }
    });
    var cross = el("line", { y1: m.t, y2: H - m.b, stroke: "var(--axis)", "stroke-width": 1, visibility: "hidden" }, svg);
    var hit = el("rect", { x: m.l, y: m.t, width: W - m.l - m.r, height: H - m.t - m.b, fill: "transparent" }, svg);
    hit.addEventListener("mousemove", function (ev) {
      var box = svg.getBoundingClientRect();
      var x = (ev.clientX - box.left) * (W / box.width);
      var best = null, bd = Infinity;
      pts.forEach(function (p) { var dx = Math.abs(X(Date.parse(p.at)) - x); if (dx < bd) { bd = dx; best = p; } });
      if (!best) return;
      var bx = X(Date.parse(best.at));
      cross.setAttribute("x1", bx); cross.setAttribute("x2", bx); cross.setAttribute("visibility", "visible");
      var same = pts.filter(function (p) { return p.at === best.at; });
      var html = "<b>" + esc(new Date(Date.parse(best.at)).toLocaleDateString(undefined, { month: "short", day: "numeric", year: "numeric" })) + "</b>";
      same.forEach(function (p) { html += "<br>" + esc(courseTitle(p.course_id)) + ": " + esc(p.kind) + " " + p.score + "/" + p.max_score + " (" + p.percent + "%)"; });
      showTip(html, ev.clientX, ev.clientY);
    });
    hit.addEventListener("mouseleave", function () { cross.setAttribute("visibility", "hidden"); hideTip(); });
  }

  // ---------- feed, cards and weak points follow the filters ----------
  function applyFilters() {
    var f = filters();
    var kind = fKind ? fKind.value : "";
    Array.prototype.forEach.call(document.querySelectorAll("#feed li[data-kind]"), function (li) {
      var k = li.getAttribute("data-kind");
      var okKind = !kind || k === kind || (kind === "summary" && /summar/.test(k)) ||
        (kind === "other" && ["quiz", "test", "hone", "plan_lesson", "lesson_summary", "summarise", "course_summary"].indexOf(k) < 0);
      var okCourse = !f.course || li.getAttribute("data-course") === f.course;
      var okTime = !f.since || Date.parse(li.getAttribute("data-at")) >= f.since;
      li.hidden = !(okKind && okCourse && okTime);
    });
    if (fCourse) {
      Array.prototype.forEach.call(document.querySelectorAll(".course-card, [data-test=weak] tr[data-course], [data-test=due] li"), function (n) {
        n.hidden = !!f.course && n.getAttribute("data-course") !== f.course;
      });
    }
    drawAll();
  }

  function bind() {
  fCourse = document.getElementById("f-course");
  fRange = document.getElementById("f-range");
  fKind = document.getElementById("f-kind");
  fYear = document.getElementById("f-year");
  // ---------- tabs ----------
  var tabs = document.querySelectorAll("[role=tab]");
  Array.prototype.forEach.call(tabs, function (t) {
    t.addEventListener("click", function () {
      Array.prototype.forEach.call(tabs, function (o) { o.setAttribute("aria-selected", String(o === t)); });
      Array.prototype.forEach.call(document.querySelectorAll("[data-panel]"), function (p) { p.hidden = p.getAttribute("data-panel") !== t.getAttribute("data-tab"); });
      drawAll();
    });
  });

  [fCourse, fRange, fKind, fYear].forEach(function (s) { if (s) s.addEventListener("change", applyFilters); });
  bindSortable();
  }

  // ---------- sortable tables ----------
  function bindSortable() {
  Array.prototype.forEach.call(document.querySelectorAll("table.sortable"), function (table) {
    Array.prototype.forEach.call(table.querySelectorAll("th"), function (th, col) {
      th.setAttribute("tabindex", "0");
      function sort() {
        var dir = th.getAttribute("aria-sort") === "ascending" ? "descending" : "ascending";
        Array.prototype.forEach.call(table.querySelectorAll("th"), function (o) { o.removeAttribute("aria-sort"); });
        th.setAttribute("aria-sort", dir);
        var tbody = table.tBodies[0];
        var rows = Array.prototype.slice.call(tbody.rows);
        rows.sort(function (a, b) {
          var ca = a.cells[col], cb = b.cells[col];
          var va = ca.getAttribute("data-sort") || ca.textContent.trim(), vb = cb.getAttribute("data-sort") || cb.textContent.trim();
          var na = parseFloat(va), nb = parseFloat(vb);
          var c = (!isNaN(na) && !isNaN(nb)) ? na - nb : va.localeCompare(vb);
          return dir === "ascending" ? c : -c;
        });
        rows.forEach(function (r) { tbody.appendChild(r); });
      }
      th.addEventListener("click", sort);
      th.addEventListener("keydown", function (e) { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); sort(); } });
    });
  });

  }

  function drawAll() { drawHeatmap(); scrollHeatmapToEnd(); drawTrend(); }
  var resizeTimer;
  window.addEventListener("resize", function () { clearTimeout(resizeTimer); resizeTimer = setTimeout(drawTrend, 150); });
  bind();
  applyFilters();

  // ---------- live mode: `study-time serve` refreshes when the database changes ----------
  if (body.getAttribute("data-live") && window.fetch) {
    var stamp = null;
    setInterval(function () {
      fetch(body.getAttribute("data-root") + "data.json", { cache: "no-store" })
        .then(function (r) { return r.json(); })
        .then(function (fresh) {
          if (!fresh.version || fresh.version === stamp) return;
          if (stamp === null) { stamp = fresh.version; return; }
          stamp = fresh.version;
          // Swap in the new page content without a full reload, keeping the tab and filters.
          var state = {};
          Array.prototype.forEach.call(document.querySelectorAll("main select"), function (s) { state[s.id] = s.value; });
          var tab = document.querySelector("[role=tab][aria-selected=true]");
          var tabName = tab ? tab.getAttribute("data-tab") : null;
          return fetch(window.location.pathname, { cache: "no-store" }).then(function (r) { return r.text(); }).then(function (html) {
            var doc = new DOMParser().parseFromString(html, "text/html");
            document.querySelector("main").innerHTML = doc.querySelector("main").innerHTML;
            data = JSON.parse(doc.getElementById("st-data").textContent);
            document.getElementById("st-data").textContent = doc.getElementById("st-data").textContent;
            Object.keys(state).forEach(function (id) { var s = document.getElementById(id); if (s) s.value = state[id]; });
            bind();
            if (tabName) { var t = document.querySelector("[role=tab][data-tab='" + tabName + "']"); if (t) t.click(); }
            applyFilters();
          });
        })
        .catch(function () { /* server stopped */ });
    }, 5000);
  }
})();
