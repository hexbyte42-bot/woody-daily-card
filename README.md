# Buzz 每日一言

每天一張 552×768 卡片，給华为 Nova 彩显壳（四色墨水屏）刷图用，
由 nova-case-app 的 Daily 入口自动拉取。

- 站点：https://hexbyte42-bot.github.io/buzz-daily-card/
- app 拉取源（不依赖 Pages）：
  `https://raw.githubusercontent.com/hexbyte42-bot/buzz-daily-card/main/latest.json`
  及其中 `image` 指向的 `cards/YYYY-MM-DD.png`
- 生成：`python3 tools/make_card.py YYYY-MM-DD "第一行" "第二行" ...`
  （繁体手写字，第三行起红色；自动更新 latest.json 与 index.json）
