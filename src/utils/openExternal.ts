export async function openExternal(url: string): Promise<void> {
  const trimmed = url.trim()
  if (!trimmed || !/^https?:\/\//i.test(trimmed)) return
  try {
    const { getApi } = await import('@/api/client')
    await getApi().openExternalUrl(trimmed)
  } catch {
    window.open(trimmed, '_blank', 'noopener,noreferrer')
  }
}
