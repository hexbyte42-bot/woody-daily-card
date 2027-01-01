# Woody 每日一言

每天兩份 552×768 卡片，給华为 Nova 彩显壳（四色墨水屏）刷图用，
由 nova-case-app 的 Daily 入口自动拉取、下载时可选：
原卡 `cards/YYYY-MM-DD.png`（程序化简笔画）與海報版
`cards/YYYY-MM-DD-poster.png`（AI 場景圖吸附四色）。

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
- 海報版：`python3 tools/make_poster_card.py YYYY-MM-DD --scene AI原圖
  --scene-name "場景名" "第一行" "第二行"`（`--majority N` 清理遍數
  預設 2；`--focus-y 0..1` 裁切錨點預設 0=頂部，因海報提示詞把原圖
  底部留白給文案區；`--dry-run --out PATH` 只出圖不動 JSON/index）。
  場景 cover 裁到頂部 552×560，用 `tools/ink_snap.py` 邏輯（redmean
  最近色 + 3×3 majority 清理、無抖動）吸附到面板精確四色
  黑/白/黃(245,205,0)/紅(200,0,0)；底部 208px 白底文案區：分隔線、
  兩行繁體手寫字（說全、不省略）、日期（居中於印章左側空間）、
  Woody 紅印章（複用 make_card.stamp_seal，抖動種子為「日期-poster」，
  與原卡落點不同），文案區像素最後吸附回精確四色，成品只有四色。
  文案用海報專屬短句、與原卡同日不同句：海報句跟著場景寫、底部區
  只容兩行，原卡 3–4 行天氣日常文案塞不下也不必重複，兩份各說各的。
  供能門：印出並記錄 non_white/vAdj/hAdj/peak64（64 行滑窗 vAdj 峰值）
  指標，hAdj > 10.5%（真機驗證安全線）時報錯退出碼 2、不產出任何
  文件；`--force` 可強行產出，但 metrics.h_adj_pass=false 留痕。
- JSON 結構：每日期條目（cards/YYYY-MM-DD.json、index.json 元素、
  latest.json）可帶 `poster` 欄位
  `{image, text[2行], scene, seal{dx,dy,angle}, metrics{non_white_pct,
  v_adj_pct, h_adj_pct, peak64_v_adj_pct, h_adj_pass}}`；無海報時該
  欄位缺省。舊 app 只讀 latest.json 的 date/image，不受影響。
  海報可先於原卡生成：先建 stub 條目 `{date, image: null, text: [],
  poster: {...}}` 進 index，latest.json 永遠指向最新一張有原卡的
  日期（不會提前跳到只有海報的日期）；之後 make_card.py 生成該日
  原卡時保留 poster 欄位不覆蓋，海報文件存在也不阻止原卡生成
  （make_card 無「已存在跳過」邏輯，永遠重生成當日原卡）。
