我们用同一组单词：`app, apple, apply, banana`，分别画出 **Trie** 和 **Radix Tree（压缩 Trie）**。

> 
> 约定：
> 
> 
> - `★` = is_end，代表这里是一个完整单词终点
> - 边上面标注内容就是这条分支存储的数据

## 单词集合

```plaintext
app
apple
apply
banana
```

---

# 1. 普通 Trie（一字一条边，不压缩）

每个边只存**单个字符**

```plaintext
root
├─ a
│  └─ p
│     └─ p ★ (app)
│        ├─ l
│        │  ├─ e ★ (apple)
│        │  └─ y ★ (apply)
└─ b
   └─ a
      └─ n
         └─ a
            └─ n
               └─ a ★ (banana)
```

节点统计：
a → p → p → l → e
a → p → p → l → y
b → a → n → a → n → a
👉 一共 **13 个节点**，大量单节点链（banana 这条链全是单点分支）

---

# 2. Radix Tree（压缩 Trie，合并连续单分支）

只要一个节点只有**唯一子节点**，就把路径合并，边上存一整段字符串

```
root
├─ "app" ★
│  └─ "l"
│     ├─ "e" ★ (apple)
│     └─ "y" ★ (apply)
└─ "banana" ★
```

节点统计：
root → "app" → "l" → "e"
root → "app" → "l" → "y"
root → "banana"
👉 仅 **5 个节点**

> 
> 解释压缩过程：
> 
> 
> - b 后面一路都是单分支：`b→a→n→a→n→a`，没有分叉，直接合并成一条边 `"banana"`
> - `a→p→p` 连续单分支，合并成 `"app"`，并且这里本身是单词（app），打上★
> - `"app"` 之后遇到分叉（e /y），不能继续合并；所以分出子边 `"l"`，再往下分 `"e"` / `"y"`

---

# 3. 再追加一个单词 `application`，看分裂（split）

新增单词：`application`
单词列表：`app, apple, apply, banana, application`

### Trie（新增后）

```plaintext
root
├─ a
│  └─ p
│     └─ p ★
│        ├─ l
│        │  ├─ e ★
│        │  └─ y ★
│        └─ l
│           └─ i
│              └─ c
│                 └─ a
│                    └─ t
│                       └─ i
│                          └─ o
│                             └─ n ★
└─ b
   └─ a
      └─ n
         └─ a
            └─ n
               └─ a ★
```

### Radix Tree（发生 split，这是 Radix 核心操作）

原来：`"app"` ★ → `"l"` 分支（e/y）
新增 `application`：`app + lication`
公共前缀：`app`；后面是两条不同后缀：`l` 和 `lication`
所以在 `"app"` 节点下面**分裂**：

```paintext
root
├─ "app" ★
│  ├─ "l"
│  │  ├─ "e" ★ (apple)
│  │  └─ "y" ★ (apply)
│  └─ "lication" ★ (application)
└─ "banana" ★
```

✅ 一目了然：只在**分叉点**才新建分支节点，没有多余节点。

---

# 4. 对比小结表（这个例子里）

表格

| 项目     | Trie             | Radix Tree                        |
| -------- | ---------------- | --------------------------------- |
| 边存储   | 单个字符         | 一段字符串                        |
| 节点数量 | 多，链式爆炸     | 少，合并单分支                    |
| 操作难点 | 简单，逐个字符走 | 需要 split（插入）、merge（删除） |
| 遍历     | 每次走一个字符   | 每次比较一段前缀，需要部分匹配    |
| 适合     | 字符集小、短词   | 长前缀多、路由、URL               |

---

# 5. 补充区分 Linux 那个特殊 radix-tree（避免混淆）

上面这个是**标准压缩 Radix / Compressed Trie**（httprouter、ART 这种）。
Linux legacy radix-tree **不是这种压缩版本！**
它是固定每层 6bit、固定分层，不会合并长链，本质是多级稀疏数组，和上面这个图完全不是一个形态。
