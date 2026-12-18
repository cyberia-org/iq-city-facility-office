const FALLBACK = [
  { id: 1, name: "Plumbing & Water Supply", category: "Maintenance", desk: "Helpdesk Counter A", note: "Leakage, pressure, and pipeline requests." },
  { id: 2, name: "Electrical & Power Backup", category: "Utilities", desk: "Utilities Desk", note: "Meter checks, DG backup, and common lighting." },
  { id: 3, name: "Lift & Common Area Upkeep", category: "Maintenance", desk: "Helpdesk Counter A", note: "Elevator servicing and lobby upkeep." },
  { id: 4, name: "Housekeeping & Waste Collection", category: "Utilities", desk: "Sanitation Desk", note: "Daily tower cleaning and waste pickup." },
  { id: 5, name: "Gate Pass & Visitor Access", category: "Security", desk: "Security Desk", note: "Resident ID cards and visitor gate passes." },
  { id: 6, name: "Vehicle & Parking Sticker", category: "Security", desk: "Security Desk", note: "Two-wheeler and four-wheeler sticker issue." },
  { id: 7, name: "Clubhouse & Sports Booking", category: "Community", desk: "Community Desk", note: "Hall, court, and community space slots." },
  { id: 8, name: "Move-In / Move-Out NOC", category: "Community", desk: "Admin Counter", note: "Shifting clearance and tenant registration." },
];

let wasm = null;
try {
  wasm = await import("./pkg/facility_wasm.js");
  await wasm.default();
} catch (e) {
  console.info("WASM unavailable, using fallback", e.message);
  wasm = null;
}

const getServices = (c) =>
  wasm
    ? JSON.parse(wasm.services_json(c))
    : FALLBACK.filter((s) => c === "All" || s.category === c);

const getCount = (ids) =>
  wasm
    ? wasm.checklist_count(ids.join(","))
    : new Set(ids.filter((id) => FALLBACK.some((s) => s.id === id))).size;

const cats = ["All", "Maintenance", "Utilities", "Security", "Community"];
let cur = "All";
let picks = [];
const tabs = document.getElementById("tabs");
const list = document.getElementById("items");
const cnt = document.getElementById("count");

function upd() {
  if (cnt) cnt.textContent = String(getCount(picks));
}

function render() {
  if (!tabs || !list) return;
  tabs.replaceChildren(
    ...cats.map((c) => {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = c;
      b.setAttribute("role", "tab");
      b.setAttribute("aria-selected", String(c === cur));
      b.onclick = () => {
        cur = c;
        render();
      };
      return b;
    })
  );
  list.replaceChildren(
    ...getServices(cur).map((s) => {
      const li = document.createElement("li");
      const info = document.createElement("div");
      info.className = "item-info";
      const title = document.createElement("strong");
      title.textContent = s.name;
      const meta = document.createElement("span");
      meta.className = "item-meta";
      meta.textContent = `${s.desk} · ${s.note}`;
      info.append(title, meta);
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = "Add to Checklist";
      b.onclick = () => {
        picks.push(s.id);
        upd();
      };
      li.append(info, b);
      return li;
    })
  );
  upd();
}

const clearBtn = document.getElementById("clear");
if (clearBtn) {
  clearBtn.onclick = () => {
    picks = [];
    upd();
  };
}
render();
