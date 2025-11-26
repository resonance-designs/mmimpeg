<template>
  <div class="app">
    <header class="topbar">
      <div class="brand">MMIMpeg</div>
      <button class="secondary" type="button" @click="showSettings = true">Settings</button>
    </header>

    <div class="content">
      <div class="field-row">
        <input type="text" v-model="inputPath" placeholder="Input file path" />
        <button type="button" @click="pickInput">Browse...</button>
      </div>
      <div class="field-row">
        <input type="text" v-model="outputPath" placeholder="Output file path" />
        <button type="button" @click="pickOutput">Browse...</button>
      </div>

      <div class="actions">
        <button :disabled="isRunning" @click="convert">Convert Video</button>
        <button v-if="isRunning" class="secondary" type="button" @click="cancel">Cancel</button>
      </div>
      <p>{{ status }}</p>
      <div class="log-panel">
        <div class="log-header">
          <span>FFmpeg Output</span>
          <span v-if="isRunning" class="pill">Running</span>
        </div>
        <pre class="log-body">{{ logs.join('\n') }}</pre>
      </div>
    </div>

    <div v-if="showSettings" class="modal-backdrop" @click.self="closeSettings">
      <div class="modal">
        <header class="modal-header">
          <h2>Settings</h2>
          <button type="button" class="icon" @click="closeSettings">×</button>
        </header>
        <div class="modal-body">
          <label class="toggle">
            <input type="checkbox" v-model="useCustomPaths" />
            <span>Use my own FFmpeg binaries</span>
          </label>
          <div class="field-row">
            <input
              type="text"
              v-model="customFfmpeg"
              placeholder="Path to ffmpeg binary"
              :disabled="!useCustomPaths"
            />
            <button type="button" @click="pickCustomFfmpeg" :disabled="!useCustomPaths">Browse...</button>
          </div>
          <div class="field-row">
            <input
              type="text"
              v-model="customFfprobe"
              placeholder="Path to ffprobe binary"
              :disabled="!useCustomPaths"
            />
            <button type="button" @click="pickCustomFfprobe" :disabled="!useCustomPaths">Browse...</button>
          </div>
        </div>
        <footer class="modal-footer">
          <button type="button" class="secondary" @click="closeSettings">Close</button>
          <button type="button" @click="saveSettings">Save</button>
        </footer>
      </div>
    </div>
  </div>
</template>

<script setup>
import { onMounted, onBeforeUnmount, ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { open, save } from '@tauri-apps/plugin-dialog';
import { listen } from '@tauri-apps/api/event';

const inputPath = ref('');
const outputPath = ref('');
const status = ref('');
const showSettings = ref(false);
const useCustomPaths = ref(false);
const customFfmpeg = ref('');
const customFfprobe = ref('');
const isRunning = ref(false);
const logs = ref([]);
let unlistenFns = [];

async function convert() {
  if (!inputPath.value || !outputPath.value) {
    status.value = 'Please provide both input and output paths';
    return;
  }

  try {
    isRunning.value = true;
    logs.value = [];
    status.value = 'Starting conversion...';

    const payload = {
      input: inputPath.value,
      output: outputPath.value
    };

    if (useCustomPaths.value) {
      payload.custom_ffmpeg = customFfmpeg.value.trim();
      payload.custom_ffprobe = customFfprobe.value.trim();
    }

    const result = await invoke('convert_video', payload);
    status.value = result;
    isRunning.value = false;
  } catch (err) {
    status.value = 'Error: ' + String(err);
    isRunning.value = false;
  }
}

async function cancel() {
  try {
    await invoke('cancel_conversion');
    status.value = 'Conversion cancelled.';
  } catch (err) {
    status.value = 'Error: ' + String(err);
  } finally {
    isRunning.value = false;
  }
}

function closeSettings() {
  showSettings.value = false;
}

function saveSettings() {
  // no-op for now; closing persists via v-model bindings
  showSettings.value = false;
}

// File pickers
async function pickInput() {
  const selected = await open({
    multiple: false,
    directory: false,
    filters: [{ name: 'Videos', extensions: ['mp4', 'mov', 'mkv', 'avi', 'mpeg', 'mpg'] }]
  });
  if (typeof selected === 'string') {
    inputPath.value = selected;
  }
}

async function pickOutput() {
  const selected = await save({
    filters: [{ name: 'Videos', extensions: ['mp4', 'mov', 'mkv', 'avi', 'mpeg', 'mpg'] }]
  });
  if (selected) {
    outputPath.value = selected;
  }
}

async function pickCustomFfmpeg() {
  const selected = await open({
    multiple: false,
    directory: false
  });
  if (typeof selected === 'string') {
    customFfmpeg.value = selected;
  }
}

async function pickCustomFfprobe() {
  const selected = await open({
    multiple: false,
    directory: false
  });
  if (typeof selected === 'string') {
    customFfprobe.value = selected;
  }
}

onMounted(async () => {
  const unlistenOutput = await listen('ffmpeg-output', (event) => {
    logs.value.push(String(event.payload));
    if (logs.value.length > 500) {
      logs.value.shift();
    }
  });
  const unlistenComplete = await listen('ffmpeg-complete', (event) => {
    status.value = String(event.payload);
    isRunning.value = false;
  });
  unlistenFns = [unlistenOutput, unlistenComplete];
});

onBeforeUnmount(() => {
  unlistenFns.forEach((fn) => fn());
  unlistenFns = [];
});
</script>

<style scoped>
.field-row {
  display: flex;
  gap: 0.5em;
  align-items: center;
}
input {
  display: block;
  margin: 0.5em 0;
  padding: 0.5em;
  width: 100%;
  flex: 1;
}
button {
  margin-top: 0.5em;
  padding: 0.5em 1em;
  cursor: pointer;
}
.actions {
  display: flex;
  gap: 0.75em;
  align-items: center;
}
.app {
  min-height: 100vh;
  background: #f6f6f8;
}
.topbar {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.25rem 0.75rem;
  background: #0f172a;
  color: #fff;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.14);
  z-index: 100;
  height: 42px;
}
.brand {
  font-weight: 700;
  letter-spacing: 0.02em;
}
.content {
  padding: 3.5rem 1rem 1.5rem;
  max-width: 960px;
  margin: 0 auto;
}
.secondary {
  background: #f4f4f4;
  border: 1px solid #ccc;
  color: #333;
}
.settings {
  margin: 1em 0;
  padding: 1em;
  border: 1px solid #ccc;
  border-radius: 8px;
}
.settings h2 {
  margin: 0 0 0.5em 0;
}
.toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.5em;
  margin-bottom: 0.5em;
}
.settings input[disabled] {
  background: #f4f4f4;
  color: #888;
}
.log-panel {
  margin-top: 1em;
  border: 1px solid #e0e0e0;
  border-radius: 8px;
  background: #fff;
  overflow: hidden;
}
.log-header {
  display: flex;
  justify-content: space-between;
  padding: 0.5rem 0.75rem;
  background: #f3f4f6;
  font-weight: 600;
  align-items: center;
}
.log-body {
  margin: 0;
  padding: 0.75rem;
  max-height: 220px;
  overflow: auto;
  background: #0b1220;
  color: #d5e0ff;
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", "Courier New", monospace;
  font-size: 12px;
  white-space: pre-wrap;
}
.pill {
  padding: 0.1rem 0.5rem;
  border-radius: 999px;
  background: #e0e7ff;
  color: #1d2a5c;
  font-size: 12px;
  font-weight: 600;
}
.modal-backdrop {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.35);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1rem;
  z-index: 1000;
}
.modal {
  background: #fff;
  color: #111;
  border-radius: 10px;
  width: min(520px, 100%);
  box-shadow: 0 15px 35px rgba(0, 0, 0, 0.25);
  display: flex;
  flex-direction: column;
}
.modal-header,
.modal-footer {
  padding: 0.75rem 1rem;
  display: flex;
  align-items: center;
  justify-content: space-between;
  border-bottom: 1px solid #ececec;
}
.modal-footer {
  border-top: 1px solid #ececec;
  border-bottom: none;
  gap: 0.5rem;
}
.modal-body {
  padding: 1rem;
}
.modal-header h2 {
  margin: 0;
}
.icon {
  border: none;
  background: transparent;
  font-size: 1.25rem;
  padding: 0.25rem 0.5rem;
  line-height: 1;
}
p {
  margin-top: 1em;
  font-weight: bold;
}
</style>
