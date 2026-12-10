# bible-rs

一部可执行的 Rust《圣经》改编。叙事用状态与事件表达，对话和诗歌保留文字表现力。不是译本，也不是会按现代规律演化的物理模拟。

**进度：17 章（创世记 1–17）。** 当前范围是 66 卷；章号与节号沿用底本。每章一个模块和一个 Git 提交。

## 运行

```sh
cargo run -- --list
cargo run -- Genesis 1
cargo test --locked
```

## 底本

[eBible.org 的 World English Bible（engwebp）](https://www.ebible.org/find/show.php?id=engwebp)，公有领域英文文本。使用 [USFM 下载包](https://ebible.org/Scriptures/engwebp_usfm.zip)，SHA-256：`97241a139e4ef0f0e8e544b28eb56e2cf2f3ccfdb7f40856851eb333e5065c1a`。代码和运行输出是改编，不用原译本名称冒充原文，也不引入底本中的脚注作为叙事。
