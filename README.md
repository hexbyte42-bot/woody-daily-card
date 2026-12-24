# Woody 每日一言

每天一張 552×768 卡片，給华为 Nova 彩显壳（四色墨水屏）刷图用，
由 nova-case-app 的 Daily 入口自动拉取。

- 站点：https://hexbyte42-bot.github.io/buzz-daily-card/
- app 拉取源（不依赖 Pages）：
  `https://raw.githubusercontent.com/hexbyte42-bot/buzz-daily-card/main/latest.json`
  及其中 `image` 指向的 `cards/YYYY-MM-DD.png`
- 生成：`python3 tools/make_card.py YYYY-MM-DD "第一行" "第二行" ...`
  （繁体手写字，第三行起红色；自动更新 latest.json 与 index.json）
- 简笔画：`tools/motifs.py` 程序化线条小画 14 种轮换——cat 猫、moon 月亮星星、
  plane 纸飞机、lighthouse 灯塔、whale 鲸鱼、balloon 热气球、tree 小树、
  umbrella 雨伞、sailboat 帆船、firefly 萤火虫罐、telescope 望远镜、
  sun 睡着的太阳、lantern 灯笼、bee 蜜蜂。黑线+红/黄点缀，
  线宽 ≥5px 保证四色墨水屏不碎。选图：先按当天文字关键词匹配主题
  （如燈/光/夜→lantern、雨→umbrella），无匹配则按日期轮换；
  `make_card.py --motif NAME 日期 "行"...` 可指定。motif 名写入卡片 JSON。
- 印章：署名右侧 Woody 头像印——红印内白线简笔画 Woody 现在的头像（奶油色毛绒圆润小人：连帽圆身+脸盘+豆眼+微笑+腮红点，头戴牛仔帽呼应胡迪），
  配英文名「Woody」，程序化绘制（motifs.draw_seal），每张都有。
