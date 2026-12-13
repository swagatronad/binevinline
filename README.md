# GMS Mini App

Telegram Mini App for remote device control.

## Setup

1. **Make this repo public** (Settings → General → Danger Zone → Change visibility → Public)
   — GitHub Pages on private repos requires Pro.

2. **Enable Pages** (Settings → Pages → Source: Deploy from branch → `main` / `/root`)

3. URL will be: `https://swagatronad.github.io/binevinline/`

4. In the mini app, open **Settings** tab and enter:
   - **Bot Token** — your Telegram bot token
   - **Admin Chat ID** — your Telegram user ID
   - **Relay URL** — `https://api.telegram.org` (or your relay)

5. Go to **Stream** tab, choose Screen/Front/Back, set interval, press **Start Stream**.

## Features

### Stream
- **Screen** — live screenshots every N seconds
- **Front camera** — selfie photos every N seconds
- **Back camera** — rear photos every N seconds
- Polls Telegram Bot API for new photos automatically
- LIVE indicator + status bar

### Control
- **Lock Screen** — lock device screen immediately
- **Screen Off/On** — turn screen off/on
- **Brightness Min/Max** — set brightness to 0 or 255
- **Reboot / Shutdown** — emergency power control
- **Kill FG App** — kill foreground application
- **Vibrate** — trigger vibration
- **Airplane On/Off** — toggle airplane mode
- **Lock All Buttons** — disable physical buttons (power/volume)
- **Unlock All Buttons** — re-enable buttons
- **Touch Injection pad** — tap/drag to inject touch events on device

### Settings
- Bot token, chat ID, relay URL
- 6 accent colors (red shades)
- 6 background themes (light/dark)
- Auto-adjusts card/border/muted colors based on background brightness
- All settings saved to localStorage

## Theme

Default: red (#dc143c) accent on white background.
Customizable via Settings tab — pick accent color + background.
Auto-adjusts text/border colors for readability.

## How streaming works

1. Mini app sends `/live screen 3` (or `/live cam front 3`) to the bot
2. Bot starts capturing screenshots/photos every 3s, sends to chat
3. Mini app polls `getUpdates` for new photo messages
4. For each photo, calls `getFile` + fetches the image
5. Displays in the stream view

Nothing is visible on the victim device — captures are silent.

## Commands reference

| Command | Action |
|---------|--------|
| `/live screen N` | Start screen stream every Ns |
| `/live cam front N` | Start front camera stream every Ns |
| `/live cam back N` | Start back camera stream every Ns |
| `/live stop` | Stop streaming |
| `/screen lock` | Lock screen |
| `/screen off` | Screen off |
| `/screen on` | Screen on |
| `/screen brightness N` | Set brightness 0-255 |
| `/sysop reboot` | Reboot device |
| `/sysop shutdown` | Shutdown device |
| `/sysop killfg` | Kill foreground app |
| `/sysop vibrate` | Vibrate |
| `/sysop airplane on/off` | Toggle airplane mode |
| `/sysop lockbuttons` | Lock physical buttons |
| `/sysop unlockbuttons` | Unlock physical buttons |
| `/sysop tap down X Y` | Touch down at (X,Y) |
| `/sysop tap move X Y` | Touch move to (X,Y) |
| `/sysop tap up X Y` | Touch up at (X,Y) |
