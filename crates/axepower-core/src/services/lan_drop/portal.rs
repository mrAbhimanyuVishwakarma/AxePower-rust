/// Responsive embedded HTML/CSS/JS web portal served to phones on the local network.
/// Zero external CDN calls so it works 100% offline.
pub const LAN_DROP_PORTAL_HTML: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width,initial-scale=1" />
<title>AxePower LAN Drop</title>
<style>
  :root { --bg:#090a0d; --card:#14161c; --border:#2a2d35; --accent:#3b82f6; --fg:#f3f4f6; --muted:#9ca3af; }
  * { box-sizing:border-box; }
  body { margin:0; font-family:system-ui,-apple-system,sans-serif; background:var(--bg); color:var(--fg); padding:16px; }
  .wrap { max-width:560px; margin:0 auto; }
  .brand { display:flex; align-items:center; justify-content:space-between; margin-bottom:14px; }
  h1 { font-size:20px; margin:0; }
  .badge { font-size:12px; color:#10b981; border:1px solid #10b98155; padding:3px 9px; border-radius:99px; }
  .card { background:var(--card); border:1px solid var(--border); border-radius:14px; padding:16px; margin-bottom:14px; }
  h2 { font-size:14px; margin:0 0 10px; color:var(--muted); text-transform:uppercase; letter-spacing:.05em; }
  input[type=file], textarea { width:100%; background:#0f1117; color:var(--fg); border:1px solid var(--border); border-radius:10px; padding:10px; font-size:14px; }
  textarea { min-height:84px; resize:vertical; }
  button { background:var(--accent); color:#fff; border:0; border-radius:10px; padding:10px 14px; font-size:14px; font-weight:600; cursor:pointer; }
  button.sec { background:#20232b; border:1px solid var(--border); }
  .row { display:flex; gap:8px; margin-top:10px; flex-wrap:wrap; }
  .file { display:flex; justify-content:space-between; align-items:center; padding:8px 0; border-bottom:1px solid #21232b; font-size:14px; }
  .file:last-child { border-bottom:0; }
  a { color:#60a5fa; text-decoration:none; }
  .msg { font-size:13px; color:#10b981; margin-top:8px; min-height:18px; }
</style>
</head>
<body>
<div class="wrap">
  <div class="brand"><h1>⚡ AxePower LAN Drop</h1><span class="badge">Offline Local Wi-Fi</span></div>
  <div class="card">
    <h2>Send File to PC</h2>
    <input id="file" type="file" />
    <div class="row"><button onclick="uploadFile()">Upload File</button></div>
    <div id="upMsg" class="msg"></div>
  </div>
  <div class="card">
    <h2>Clipboard / Notes Sync</h2>
    <textarea id="note" placeholder="Type or paste a note to send to your PC..."></textarea>
    <div class="row"><button onclick="sendNote()">Send Note</button><button class="sec" onclick="refreshAll()">Refresh</button></div>
    <div id="noteList" style="margin-top:10px;font-size:13px;color:#d1d5db;"></div>
  </div>
  <div class="card">
    <h2>Files on PC</h2>
    <div id="files">Loading...</div>
  </div>
  <div class="card">
    <h2>Music Remote</h2>
    <div id="nowPlaying" style="font-size:13px;color:#d1d5db;margin-bottom:8px;">Stopped</div>
    <div class="row">
      <button class="sec" onclick="music('prev')">Prev</button>
      <button onclick="music('toggle')">Play / Pause</button>
      <button class="sec" onclick="music('next')">Next</button>
    </div>
  </div>
</div>
<script>
const params = new URLSearchParams(location.search);
const TOKEN = params.get('token') || '';
const H = () => ({ 'X-AxePower-Token': TOKEN });
async function uploadFile() {
  const f = document.getElementById('file').files[0];
  if (!f) return;
  const fd = new FormData(); fd.append('file', f);
  const r = await fetch('/api/upload?token=' + encodeURIComponent(TOKEN), { method:'POST', headers:H(), body:fd });
  document.getElementById('upMsg').textContent = r.ok ? 'Uploaded: ' + f.name : 'Upload failed (' + r.status + ')';
  refreshAll();
}
async function sendNote() {
  const text = document.getElementById('note').value.trim();
  if (!text) return;
  const r = await fetch('/api/notes?token=' + encodeURIComponent(TOKEN), {
    method:'POST', headers:{...H(), 'Content-Type':'application/json'}, body:JSON.stringify({text})
  });
  if (r.ok) { document.getElementById('note').value = ''; refreshAll(); }
}
async function music(action) {
  await fetch('/api/music/' + action + '?token=' + encodeURIComponent(TOKEN), { method:'POST', headers:H() });
  refreshAll();
}
async function refreshAll() {
  const res = await fetch('/api/status?token=' + encodeURIComponent(TOKEN), { headers:H() });
  if (!res.ok) return;
  const data = await res.json();
  const filesDiv = document.getElementById('files');
  filesDiv.innerHTML = data.files.length ? data.files.map(f =>
    `<div class="file"><span>${f.name} (${f.sizeLabel})</span><a href="/api/files/${encodeURIComponent(f.name)}?token=${encodeURIComponent(TOKEN)}">Download</a></div>`
  ).join('') : '<div style="color:#7e8593;font-size:13px;">No files shared yet.</div>';
  document.getElementById('noteList').innerHTML = data.notes.slice(-5).reverse().map(n => `<div style="padding:4px 0;border-bottom:1px solid #21232b;">${n.text}</div>`).join('');
  document.getElementById('nowPlaying').textContent = data.nowPlaying || 'Stopped';
}
refreshAll();
setInterval(refreshAll, 5000);
</script>
</body>
</html>
"#;
