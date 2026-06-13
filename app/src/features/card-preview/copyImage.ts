// 复制预览图到剪贴板：JPG 自动转 PNG（解决部分 webview 复制 JPG 限制）
// 主路径用 Web Clipboard API；若 Tauri webview 受限，可在此封装内切到 Tauri 剪贴板插件。

export type CopyResult =
  | { ok: true }
  | { ok: false; reason: 'unsupported' | 'permission' | 'fetch' | 'format' | 'unknown' }

async function toPngBlob(blob: Blob): Promise<Blob> {
  if (!/^image\/jpe?g$/i.test(blob.type)) return blob
  const bitmap = await createImageBitmap(blob)
  const canvas = document.createElement('canvas')
  canvas.width = bitmap.width
  canvas.height = bitmap.height
  const ctx = canvas.getContext('2d')
  if (!ctx) return blob
  ctx.drawImage(bitmap, 0, 0)
  return await new Promise<Blob>((resolve, reject) =>
    canvas.toBlob((b) => (b ? resolve(b) : reject(new Error('png'))), 'image/png'),
  )
}

export async function copyImageToClipboard(dataUrl: string): Promise<CopyResult> {
  if (!navigator.clipboard || !('write' in navigator.clipboard)) {
    return { ok: false, reason: 'unsupported' }
  }
  try {
    const resp = await fetch(dataUrl)
    if (!resp.ok) return { ok: false, reason: 'fetch' }
    const blob = await resp.blob()
    if (!blob.type.startsWith('image/')) return { ok: false, reason: 'format' }
    const png = await toPngBlob(blob)
    await navigator.clipboard.write([new ClipboardItem({ [png.type]: png })])
    return { ok: true }
  } catch (e) {
    if (e instanceof Error && e.name === 'NotAllowedError') {
      return { ok: false, reason: 'permission' }
    }
    return { ok: false, reason: 'unknown' }
  }
}
