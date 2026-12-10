# bible-rs

一部可执行的 Rust《圣经》改编。叙事用状态与事件表达，对话和诗歌保留文字表现力。不是译本，也不是会按现代规律演化的物理模拟。

**已完成《创世记》50 章。** 本仓库到第 50 章止，不包含后续经卷。章号与节号沿用底本。每章一个模块和一个 Git 提交。

## 运行

```sh
cargo run -- --list
cargo run -- Genesis 1
cargo test --locked
```

## 跨章执行

章节按 `fn(&mut World, &mut Trace)` 执行。人物用稳定键标识，改名不会换掉原来的对象；资产、血缘、地点、建筑和盟约保存在同一个 World。单独运行第 N 章会静默执行前 N–1 章，只显示第 N 章，库调用可同时取得章末 World 和节号轨迹。

家谱、倒叙和重述不会把全体人物的时钟向前推，也不会重新初始化已存在的状态。例如第 10 章列出的族谱不因第 11 章回叙巴别而清空；以撒在第 17 章是应许中的人物，不在出生前创建人物记录。未明说的财产数量和年龄不补造。

## 底本

[eBible.org 的 World English Bible（engwebp）](https://www.ebible.org/find/show.php?id=engwebp)，公有领域英文文本。使用 [USFM 下载包](https://ebible.org/Scriptures/engwebp_usfm.zip)，SHA-256：`97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a`。代码和运行输出是改编，不用原译本名称冒充原文，也不引入底本中的脚注作为叙事。
