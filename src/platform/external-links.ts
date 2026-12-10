import { invoke } from '@tauri-apps/api/core'
import releasesUrl from './releases-url.txt?raw'
import { isDesktopRuntime } from './runtime'

export const DESKTOP_RELEASES_URL = releasesUrl.trim()

export async function openDesktopReleasesPage(): Promise<void> {
  if (isDesktopRuntime()) {
    await invoke('open_releases_page')
    return
  }

  window.open(DESKTOP_RELEASES_URL, '_blank', 'noopener,noreferrer')
}
