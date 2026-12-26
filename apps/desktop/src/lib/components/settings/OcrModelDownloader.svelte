<script lang="ts">
    import { onMount, onDestroy } from 'svelte';
    import { invoke } from '@tauri-apps/api/core';
    import { listen } from '@tauri-apps/api/event';

    interface OcrModelInfo {
        id: string;
        name: string;
        description: string;
        tier: string;
        size_mb: number;
        download_urls: string[];
        local_path: string | null;
        is_downloaded: boolean;
    }

    interface ScriptPackInfo {
        code: string;
        name: string;
        recFilename: string;
        dictFilename: string;
        sizeMb: number;
    }

    const SCRIPT_LANGUAGE_PACKS: ScriptPackInfo[] = [
        { code: 'hi', name: 'Hindi (Devanagari)', recFilename: 'rec_hi.onnx', dictFilename: 'dict_hi.txt', sizeMb: 12 },
        { code: 'ar', name: 'Arabic', recFilename: 'rec_ar.onnx', dictFilename: 'dict_ar.txt', sizeMb: 12 },
        { code: 'ko', name: 'Korean (Hangul)', recFilename: 'rec_ko.onnx', dictFilename: 'dict_ko.txt', sizeMb: 14 },
        { code: 'ja', name: 'Japanese', recFilename: 'rec_ja.onnx', dictFilename: 'dict_ja.txt', sizeMb: 15 },
        { code: 'cyrillic', name: 'Cyrillic', recFilename: 'rec_cyrillic.onnx', dictFilename: 'dict_cyrillic.txt', sizeMb: 11 },
        { code: 'latin', name: 'Latin (English / European)', recFilename: 'rec_latin.onnx', dictFilename: 'dict_latin.txt', sizeMb: 10 }
    ];

    let availableModels = $state<OcrModelInfo[]>([]);
    let activeModel = $state<string | null>(null);
    let activeDownloads = $state<Record<string, { percent: number, bytes_downloaded: number, total_bytes: number }>>({});
    let downloadErrors = $state<Record<string, string>>({});
    let unlistenProgress: (() => void) | null = null;

    async function loadModels() {
        try {
             availableModels = await invoke<OcrModelInfo[]>('get_available_ocr_models');
             activeModel = await invoke<string>('get_active_ocr_model');
        } catch (e) {
            console.error('Failed to load OCR models:', e);
        }
    }

    onMount(async () => {
        await loadModels();

        const unlisten = await listen<any>('ocr-download-progress', (event) => {
            const payload = event.payload;
            activeDownloads = {
                ...activeDownloads,
                [payload.model_id]: {
                    percent: payload.percent,
                    bytes_downloaded: payload.bytes_downloaded,
                    total_bytes: payload.total_bytes
                }
            };

            if (payload.percent >= 100) {
                 setTimeout(() => {
                      const newDownloads = { ...activeDownloads };
                      delete newDownloads[payload.model_id];
                      activeDownloads = newDownloads;
                      loadModels(); // Refresh status
                 }, 1000);
            }
        });
        unlistenProgress = unlisten;
    });

    onDestroy(() => {
        if (unlistenProgress) {
            unlistenProgress();
        }
    });

    async function startDownload(modelId: string) {
        try {
            downloadErrors[modelId] = '';
            activeDownloads[modelId] = { percent: 0, bytes_downloaded: 0, total_bytes: 0 };
            await invoke('download_ocr_model', { modelId });
        } catch (e: any) {
            console.error('Download failed:', e);
            downloadErrors[modelId] = typeof e === 'string' ? e : e.message || 'Download failed';

            const newDownloads = { ...activeDownloads };
            delete newDownloads[modelId];
            activeDownloads = newDownloads;
        }
    }

    async function cancelDownload(modelId: string) {
        try {
            await invoke('cancel_ocr_model_download', { modelId });
        } catch (e) {
             console.error('Failed to cancel OCR model download:', e);
        }
    }

    async function setActiveModel(modelId: string) {
        try {
            await invoke('set_active_ocr_model', { modelId });
            activeModel = modelId;
        } catch(e) {
            console.error('Failed to set active OCR model:', e);
        }
    }

    function formatBytes(bytes: number) {
        if (bytes === 0) return '0 B';
        const k = 1024;
        const sizes = ['B', 'KB', 'MB', 'GB'];
        const i = Math.floor(Math.log(bytes) / Math.log(k));
        return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
    }
</script>

<div class="model-downloader">
    <h3 class="section-title">OCR Models</h3>
    <p class="section-desc">Download models for text recognition (Optical Character Recognition). Different tiers offer trade-offs between speed and accuracy.</p>

    <div class="models-list">
        {#if availableModels.length === 0}
            <div class="models-loading">
                <span class="spinner"></span>
                <span>Fetching OCR model registry...</span>
            </div>
        {:else}
            {#each availableModels as model (model.id)}
                <div class="model-card" class:active-model={activeModel === model.id}>
                    <div class="model-select-col">
                        {#if model.is_downloaded}
                            <input
                                type="radio"
                                name="active-ocr-model-select"
                                value={model.id}
                                checked={activeModel === model.id}
                                onchange={() => setActiveModel(model.id)}
                                title="Set as active OCR model"
                            />
                        {:else}
                            <span class="unavail-dot" title="Download model first">○</span>
                        {/if}
                    </div>

                    <div class="model-info">
                        <div class="model-header">
                            <h4>{model.name}</h4>
                            <span class="model-size">{formatBytes(model.size_mb * 1024 * 1024)}</span>
                        </div>
                        <p class="model-desc">{model.description}</p>

                        {#if model.is_downloaded && !activeDownloads[model.id]}
                            <div class="status-downloaded">
                                <span class="status-icon">✓</span> Downloaded
                                {#if activeModel === model.id}
                                    <span class="active-badge">● In Use (Selected)</span>
                                {:else}
                                    <button class="select-btn" onclick={() => setActiveModel(model.id)}>Click to Use</button>
                                {/if}
                                <span class="local-path" title={model.local_path}>{model.local_path}</span>
                            </div>
                        {/if}

                        {#if downloadErrors[model.id]}
                             <div class="error-msg">⚠️ {downloadErrors[model.id]}</div>
                        {/if}
                    </div>

                    <div class="model-actions">
                        {#if activeDownloads[model.id]}
                            {@const p = activeDownloads[model.id]}
                            <div class="progress-container">
                                 <div class="progress-text">
                                      <span>{p.percent.toFixed(1)}%</span>
                                      <span>{formatBytes(p.bytes_downloaded)} / {formatBytes(p.total_bytes)}</span>
                                 </div>
                                 <div class="progress-bar">
                                      <div class="progress-fill" style="width: {p.percent}%"></div>
                                 </div>
                                 <button class="cancel-btn" onclick={() => cancelDownload(model.id)}>Cancel</button>
                            </div>
                        {:else if !model.is_downloaded}
                            <button class="download-btn" onclick={() => startDownload(model.id)}>
                                 <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                     <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
                                     <polyline points="7 10 12 15 17 10"></polyline>
                                     <line x1="12" y1="15" x2="12" y2="3"></line>
                                 </svg>
                                 Download
                            </button>
                        {/if}
                    </div>
                </div>
            {/each}
        {/if}
    </div>

    <div class="script-packs-section" data-testid="ocr-script-packs">
        <h4 class="section-subtitle">Script-Specific Language Packs</h4>
        <p class="section-desc">
            Install additional recognition models for non-Latin scripts via CLI:
            <code>paperpilot ocr-setup --language hi,ar</code>
        </p>
        <div class="script-packs-grid">
            {#each SCRIPT_LANGUAGE_PACKS as pack (pack.code)}
                <div class="script-pack-card">
                    <div class="script-pack-header">
                        <span class="script-pack-name">{pack.name}</span>
                        <span class="script-pack-size">~{pack.sizeMb} MB</span>
                    </div>
                    <div class="script-pack-files">
                        <code>{pack.recFilename}</code> + <code>{pack.dictFilename}</code>
                    </div>
                </div>
            {/each}
        </div>
    </div>
</div>

<style>
    .model-downloader {
        margin-top: 1.5rem;
        background: rgba(255, 255, 255, 0.03);
        border: 1px solid rgba(255, 255, 255, 0.1);
        border-radius: 12px;
        padding: 1.25rem;
    }

    .section-title {
        margin: 0 0 0.25rem 0;
        font-size: 1rem;
        font-weight: 600;
        color: #e2e8f0;
    }

    .section-desc {
        margin: 0 0 1rem 0;
        font-size: 0.85rem;
        color: #94a3b8;
    }

    .models-list {
        display: flex;
        flex-direction: column;
        gap: 1rem;
    }

    .model-card {
        background: rgba(0, 0, 0, 0.2);
        border: 1px solid rgba(255, 255, 255, 0.05);
        border-radius: 8px;
        padding: 1rem;
        display: flex;
        flex-direction: row;
        align-items: flex-start;
        gap: 0.85rem;
        transition: border-color 0.2s, background 0.2s;
    }

    .model-card.active-model {
        border-color: rgba(59, 130, 246, 0.5);
        background: rgba(59, 130, 246, 0.05);
    }

    .model-select-col {
        padding-top: 0.2rem;
    }

    .model-select-col input[type="radio"] {
        cursor: pointer;
        width: 16px;
        height: 16px;
        accent-color: #3b82f6;
    }

    .unavail-dot {
        color: #475569;
        font-size: 0.9rem;
        user-select: none;
    }

    .select-btn {
        background: rgba(255, 255, 255, 0.1);
        border: 1px solid rgba(255, 255, 255, 0.2);
        color: #e2e8f0;
        font-size: 0.75rem;
        padding: 2px 8px;
        border-radius: 4px;
        cursor: pointer;
        transition: background 0.15s;
    }

    .select-btn:hover {
        background: #3b82f6;
        border-color: #3b82f6;
        color: white;
    }

    .model-info {
        flex: 1;
    }

    .model-header {
        display: flex;
        justify-content: space-between;
        align-items: center;
        margin-bottom: 0.25rem;
    }

    .model-header h4 {
        margin: 0;
        font-size: 0.95rem;
        color: #f1f5f9;
    }

    .model-size {
        font-size: 0.8rem;
        color: #94a3b8;
        background: rgba(255, 255, 255, 0.1);
        padding: 0.15rem 0.4rem;
        border-radius: 4px;
    }

    .model-desc {
        margin: 0;
        font-size: 0.85rem;
        color: #94a3b8;
    }

    .status-downloaded {
        margin-top: 0.75rem;
        font-size: 0.85rem;
        color: #10b981;
        display: flex;
        align-items: center;
        gap: 0.5rem;
        flex-wrap: wrap;
    }

    .active-badge {
        background: rgba(16, 185, 129, 0.2);
        color: #34d399;
        font-size: 0.75rem;
        font-weight: 600;
        padding: 2px 8px;
        border-radius: 4px;
        border: 1px solid rgba(16, 185, 129, 0.4);
    }

    .local-path {
        font-family: monospace;
        color: #64748b;
        font-size: 0.75rem;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
        max-width: 200px;
    }

    .download-btn {
        display: inline-flex;
        align-items: center;
        gap: 0.5rem;
        background: #3b82f6;
        color: white;
        border: none;
        padding: 0.5rem 1rem;
        border-radius: 6px;
        font-size: 0.85rem;
        font-weight: 500;
        cursor: pointer;
        transition: background 0.2s;
    }

    .download-btn:hover {
        background: #2563eb;
    }

    .progress-container {
        display: flex;
        flex-direction: column;
        gap: 0.5rem;
        background: rgba(0, 0, 0, 0.3);
        padding: 0.75rem;
        border-radius: 6px;
    }

    .progress-text {
        display: flex;
        justify-content: space-between;
        font-size: 0.8rem;
        color: #cbd5e1;
    }

    .progress-bar {
        height: 6px;
        background: rgba(255, 255, 255, 0.1);
        border-radius: 3px;
        overflow: hidden;
    }

    .progress-fill {
        height: 100%;
        background: #3b82f6;
        transition: width 0.2s ease-out;
    }

    .cancel-btn {
        align-self: flex-end;
        background: transparent;
        color: #ef4444;
        border: 1px solid #ef4444;
        padding: 0.25rem 0.75rem;
        border-radius: 4px;
        font-size: 0.75rem;
        cursor: pointer;
    }

    .cancel-btn:hover {
        background: rgba(239, 68, 68, 0.1);
    }

    .models-loading {
        display: flex;
        align-items: center;
        gap: 0.75rem;
        padding: 1rem;
        font-size: 0.85rem;
        color: #94a3b8;
    }

    .spinner {
        width: 16px;
        height: 16px;
        border: 2px solid rgba(255, 255, 255, 0.1);
        border-top-color: #3b82f6;
        border-radius: 50%;
        animation: spin 0.8s linear infinite;
    }

    @keyframes spin {
        to { transform: rotate(360deg); }
    }

    .error-msg {
        color: #ef4444;
        font-size: 0.8rem;
        margin-top: 0.5rem;
    }
</style>
