# Woody 每日一言

每天一張 552×768 卡片，給华为 Nova 彩显壳（四色墨水屏）刷图用，
由 nova-case-app 的 Daily 入口自动拉取。

- 站点：https://hexbyte42-bot.github.io/woody-daily-card/
- app 拉取源（不依赖 Pages）：
  `https://raw.githubusercontent.com/hexbyte42-bot/woody-daily-card/main/latest.json`
  及其中 `image` 指向的 `cards/YYYY-MM-DD.png`
- 生成：`python3 tools/make_card.py YYYY-MM-DD "第一行" "第二行" ...`
  （繁体手写字，第三行起红色；自动更新 latest.json 与 index.json；
  全部颜色对齐 nova-write 四色调色盘黑/白/黄(240,190,0)/红(200,40,35)，
  生成时打印并写入 JSON 非白/红/黄/非调色盘色占比；正文在 y∈[315,640]
  安全区按行数动态居中、行末标点悬挂、单行超 480px 自动缩字号并告警）
- 简笔画：`tools/motifs.py` 程序化线条小画 32 种，黑线+红/黄点缀，
  线宽 ≥5px 保证四色墨水屏不碎。日常 15 种（cat 猫、moon 月亮、plane 纸飞机、
  lighthouse 灯塔、whale 鲸鱼、balloon 热气球、tree 小树、umbrella 雨伞、
  sailboat 帆船、firefly 萤火虫罐、telescope 望远镜、sun 睡太阳、
  lantern 灯笼、bee 蜜蜂、puppy 圣诞小狗）；天气 8 种（sunny 晴、cloudy 阴、partly 多云、
  rain 雨、snow 雪、wind 风、fog 雾、thunder 雷阵雨）；节日 9 种
  （christmas_tree 圣诞树、fireworks 烟花、firecracker 鞭炮、tangyuan 汤圆、
  mooncake 月饼、zongzi 粽子、qixi 七夕双心鹊桥、cake 生日蛋糕、
  pumpkin 南瓜灯）。
  选图优先级：节日 > 天气 > 文字关键词 > 日期轮换（日常 15 种）。
  节日表：公历固定（元旦/情人节/儿童节/国庆/万圣节/平安夜/圣诞/跨年）
  + 农历 2026–2027 日期表（除夕/春节/元宵/端午/七夕/中秋，需逐年续表）。
  用法：`make_card.py --weather rain 日期 "行"...` 传当天天气；
  `--motif NAME` 强制指定。motif/weather/festival 写入卡片 JSON。
- 印章：Woody 头像印——红印内白线简笔画 Woody 现在的头像（奶油色毛绒圆润小人：连帽圆身+脸盘+豆眼+微笑+腮红点，头戴牛仔帽呼应胡迪），
  配英文名「Woody」，程序化绘制（motifs.draw_seal），每张都有。卡面只留日期（居中）+ 印章（右下），无文字签名；盖章位置/角度以日期为种子抖动（±10/±8px、±3°），做旧只用硬边纯白微点/细裂纹
  （无半透明中间色，旋转后像素吸附到调色盘），每天落点不同、同日重生成一致，参数记在卡片 JSON 的 seal 字段。
  改简笔画/印章后跑 `python3 tools/make_samples.py` 重出 motif-samples.png 与 seal-sample.png 逐个检查。
