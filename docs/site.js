const COPY = {
  en: {
    navGithub: 'GitHub',
    navDownload: 'Download',
    heroTitle: 'Quiet Windows bypass for YouTube & Discord',
    heroLede:
      'Soft-minimal client on the Flowseal engine. One Smart check finds a working mode — then it stays out of the way in the tray.',
    ctaDownload: 'Get for Windows',
    ctaSource: 'View source',
    themeLight: 'Light',
    themeDark: 'Dark',
    downloadTitle: 'Download zapp',
    downloadCancel: 'Cancel',
    downloadConfirm: 'Download',
    archX64: 'Windows 64-bit',
    archX64Note: 'Recommended',
    archX86: 'Windows 32-bit',
    archX86Note: 'For older PCs',
    detectedX64: 'Detected: Windows 64-bit',
    detectedX86: 'Detected: Windows 32-bit',
    detectedOther: 'Windows was not detected. Choose the installer for your PC.',
    downloadReady: 'Latest release {version}',
    downloadLoading: 'Looking up the latest release…',
    downloadStarting: 'Starting download…',
    downloadFailed: 'Could not reach GitHub. Open the releases page instead.',
  },
  ru: {
    navGithub: 'GitHub',
    navDownload: 'Скачать',
    heroTitle: 'Тихий Windows-обход для YouTube и Discord',
    heroLede:
      'Soft-minimal клиент на движке Flowseal. Одна умная проверка подбирает режим — дальше zapp сидит в трее и не мешает.',
    ctaDownload: 'Скачать для Windows',
    ctaSource: 'Исходники',
    themeLight: 'Светлая',
    themeDark: 'Тёмная',
    downloadTitle: 'Скачать zapp',
    downloadCancel: 'Отмена',
    downloadConfirm: 'Скачать',
    archX64: 'Windows 64-bit',
    archX64Note: 'Рекомендуется',
    archX86: 'Windows 32-bit',
    archX86Note: 'Для старых ПК',
    detectedX64: 'Определено: Windows 64-bit',
    detectedX86: 'Определено: Windows 32-bit',
    detectedOther: 'Windows не определена. Выберите установщик для своего ПК.',
    downloadReady: 'Последний релиз {version}',
    downloadLoading: 'Ищем последний релиз…',
    downloadStarting: 'Начинаем скачивание…',
    downloadFailed: 'Не удалось связаться с GitHub. Откройте страницу релизов.',
  },
}

const RELEASES_LATEST = 'https://api.github.com/repos/krwg/zapp/releases/latest'
const RELEASES_PAGE = 'https://github.com/krwg/zapp/releases/latest'

const LANG_KEY = 'zapp.site.lang'
const THEME_KEY = 'zapp.site.theme'

function detectLang() {
  const stored = localStorage.getItem(LANG_KEY)
  if (stored === 'ru' || stored === 'en') return stored
  return navigator.language.toLowerCase().startsWith('ru') ? 'ru' : 'en'
}

function detectTheme() {
  const stored = localStorage.getItem(THEME_KEY)
  if (stored === 'light' || stored === 'dark') return stored
  return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'
}

function t(key) {
  const lang = document.documentElement.lang === 'ru' ? 'ru' : 'en'
  return COPY[lang][key] || COPY.en[key] || key
}

function applyLang(lang) {
  const dict = COPY[lang] || COPY.en
  document.documentElement.lang = lang
  document.querySelectorAll('[data-i18n]').forEach((el) => {
    const key = el.getAttribute('data-i18n')
    if (key && dict[key]) el.textContent = dict[key]
  })
  document.querySelectorAll('#lang-toggle, #lang-toggle-m').forEach((btn) => {
    btn.textContent = lang.toUpperCase()
  })
  localStorage.setItem(LANG_KEY, lang)
  renderDownloadDialog()
}

function applyTheme(theme) {
  document.documentElement.setAttribute('data-theme', theme)
  const label =
    COPY[document.documentElement.lang]?.[theme === 'dark' ? 'themeDark' : 'themeLight'] ||
    theme
  document.querySelectorAll('#theme-toggle, #theme-toggle-m').forEach((btn) => {
    btn.textContent = label
  })
  localStorage.setItem(THEME_KEY, theme)
}

function toggleLang() {
  const next = document.documentElement.lang === 'ru' ? 'en' : 'ru'
  applyLang(next)
  applyTheme(document.documentElement.getAttribute('data-theme') || 'light')
}

function toggleTheme() {
  const cur = document.documentElement.getAttribute('data-theme') || 'light'
  applyTheme(cur === 'dark' ? 'light' : 'dark')
}

function setupMenu() {
  const btn = document.getElementById('menu-toggle')
  const menu = document.getElementById('mobile-menu')
  if (!btn || !menu) return
  btn.addEventListener('click', () => {
    const open = menu.hasAttribute('hidden')
    if (open) {
      menu.removeAttribute('hidden')
      btn.setAttribute('aria-expanded', 'true')
    } else {
      menu.setAttribute('hidden', '')
      btn.setAttribute('aria-expanded', 'false')
    }
  })
}

const downloadState = {
  arch: 'x64',
  detected: 'other',
  release: null,
  loading: false,
  error: false,
}

function assetSuffix(arch) {
  return arch === 'x86' ? '_x86-setup.exe' : '_x64-setup.exe'
}

async function detectArch() {
  try {
    const uaData = navigator.userAgentData
    if (uaData?.getHighEntropyValues) {
      const hints = await uaData.getHighEntropyValues(['architecture', 'bitness', 'platform'])
      const platform = String(hints.platform || uaData.platform || '')
      if (/windows/i.test(platform)) {
        if (hints.bitness === '32') return 'x86'
        if (hints.bitness === '64') return 'x64'
        return 'x64'
      }
    }
  } catch {
    /* fall through to the user agent */
  }

  const ua = navigator.userAgent || ''
  if (!/Windows/i.test(ua)) return 'other'
  if (/Win64|x64|WOW64|amd64/i.test(ua)) return 'x64'
  return 'x86'
}

function selectedAsset() {
  const assets = downloadState.release?.assets || []
  const suffix = assetSuffix(downloadState.arch)
  return assets.find((asset) => typeof asset.name === 'string' && asset.name.endsWith(suffix)) || null
}

function renderDownloadDialog() {
  const detected = document.getElementById('download-detected')
  const status = document.getElementById('download-status')
  if (detected) {
    if (downloadState.detected === 'x64') detected.textContent = t('detectedX64')
    else if (downloadState.detected === 'x86') detected.textContent = t('detectedX86')
    else detected.textContent = t('detectedOther')
  }
  document.querySelectorAll('.download-choice').forEach((btn) => {
    const on = btn.getAttribute('data-arch') === downloadState.arch
    btn.classList.toggle('is-selected', on)
    btn.setAttribute('aria-checked', on ? 'true' : 'false')
  })
  if (!status) return
  if (downloadState.loading) status.textContent = t('downloadLoading')
  else if (downloadState.error) status.textContent = t('downloadFailed')
  else if (downloadState.release?.tag_name) {
    status.textContent = t('downloadReady').replace('{version}', downloadState.release.tag_name)
  } else status.textContent = ''
}

let releaseRequest = null

async function loadLatestRelease() {
  if (downloadState.release) return downloadState.release
  if (releaseRequest) return releaseRequest
  downloadState.loading = true
  downloadState.error = false
  renderDownloadDialog()
  releaseRequest = (async () => {
    try {
      const res = await fetch(RELEASES_LATEST, {
        headers: { Accept: 'application/vnd.github+json' },
      })
      if (!res.ok) throw new Error('release lookup failed')
      downloadState.release = await res.json()
      return downloadState.release
    } catch {
      downloadState.error = true
      return null
    } finally {
      downloadState.loading = false
      releaseRequest = null
      renderDownloadDialog()
    }
  })()
  return releaseRequest
}

function openDownloadDialog() {
  const dialog = document.getElementById('download-dialog')
  if (!dialog) return
  dialog.removeAttribute('hidden')
  document.body.classList.add('dialog-open')
  renderDownloadDialog()
  document.getElementById('download-confirm')?.focus()
  detectArch().then((arch) => {
    downloadState.detected = arch
    if (arch === 'x86' || arch === 'x64') downloadState.arch = arch
    renderDownloadDialog()
  })
  loadLatestRelease()
}

function closeDownloadDialog() {
  const dialog = document.getElementById('download-dialog')
  if (!dialog) return
  dialog.setAttribute('hidden', '')
  document.body.classList.remove('dialog-open')
}

function startAssetDownload(url, filename) {
  const link = document.createElement('a')
  link.href = url
  link.download = filename
  link.rel = 'noopener'
  document.body.appendChild(link)
  link.click()
  link.remove()
}

async function confirmDownload() {
  const status = document.getElementById('download-status')
  await loadLatestRelease()
  const asset = selectedAsset()
  if (!asset?.browser_download_url) {
    downloadState.error = true
    renderDownloadDialog()
    window.open(RELEASES_PAGE, '_blank', 'noopener')
    return
  }
  if (status) status.textContent = t('downloadStarting')
  startAssetDownload(asset.browser_download_url, asset.name)
}

function setupDownloadDialog() {
  document.querySelectorAll('[data-download]').forEach((btn) => {
    btn.addEventListener('click', openDownloadDialog)
  })
  document.querySelectorAll('.download-choice').forEach((btn) => {
    btn.addEventListener('click', () => {
      const arch = btn.getAttribute('data-arch')
      if (arch === 'x86' || arch === 'x64') {
        downloadState.arch = arch
        renderDownloadDialog()
      }
    })
  })
  document.getElementById('download-cancel')?.addEventListener('click', closeDownloadDialog)
  document.getElementById('download-confirm')?.addEventListener('click', () => {
    confirmDownload()
  })
  document.getElementById('download-dialog')?.addEventListener('click', (event) => {
    if (event.target === event.currentTarget) closeDownloadDialog()
  })
  document.addEventListener('keydown', (event) => {
    const dialog = document.getElementById('download-dialog')
    if (event.key === 'Escape' && dialog && !dialog.hasAttribute('hidden')) closeDownloadDialog()
  })
}

document.addEventListener('DOMContentLoaded', () => {
  applyLang(detectLang())
  applyTheme(detectTheme())
  setupMenu()
  setupDownloadDialog()
  document.getElementById('lang-toggle')?.addEventListener('click', toggleLang)
  document.getElementById('lang-toggle-m')?.addEventListener('click', toggleLang)
  document.getElementById('theme-toggle')?.addEventListener('click', toggleTheme)
  document.getElementById('theme-toggle-m')?.addEventListener('click', toggleTheme)
})
