# Builder Bot

Telegram bot for generating custom binaries with payment system.

## Quick Start (Termux)

```bash
pkg install python
pip install python-telegram-bot

# Edit config.py — insert token + crypto wallets
# Put gmsd_template in builder_bot/ folder

python builder_bot/bot.py
```

## User Commands

- `/start` — main menu
- `/buy` — purchase access (300 Stars or $5 crypto)
- `/build` — generate custom binary (name + size)
- `/status` — check subscription
- `/help` — full help

## Admin Commands

- `/admin` — admin panel + stats
- `/pending` — pending payments
- `/confirm <id>` — confirm payment (5 builds + 30 days)
- `/reject <id>` — reject payment
- `/grant_sub <uid> <days>` — grant subscription
- `/grant_builds <uid> <count>` — grant builds
- `/ban <uid>` / `/unban <uid>` — ban/unban
- `/stats` — statistics
- `/users` — list users
- `/broadcast <msg>` — broadcast

## Pricing

| Item | Price |
|------|-------|
| Access (5 builds + 30 days) | 300 Stars or $5 |
| Extra 5 builds | $0.1 |
