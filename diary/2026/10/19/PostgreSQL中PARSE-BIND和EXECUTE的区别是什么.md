# PostgreSQL 扩展查询协议：PARSE / BIND / EXECUTE 区别

> 
> 这三个是**PostgreSQL frontend/backend 协议消息**（扩展查询协议 Extended Query），不是普通 SQL 命令，对应**预编译语句 + 参数绑定 + 执行**的三段式流程，用来避免重复解析 SQL、防 SQL 注入。
> 完整时序：**PARSE → BIND → EXECUTE**

## 1. PARSE（解析）

**作用：把 SQL 文本编译成一个 PreparedStatement（预备语句）**

- 输入：原始 SQL 字符串 + 参数类型列表，**不带参数值**
- 做的事情：词法分析 → 语法解析 → 生成查询树、做语义检查，生成执行计划的基础结构
- 输出：给这个编译好的语句起一个名字（空名字 = 匿名预备语句），存放在后端内存
- ✅ 只做一次：**同一条 SQL 只需要 PARSE 一次**，后续反复执行不需要再解析
- 不做：**不填参数、不执行 SQL、不返回结果**

示例逻辑：

```
-- 等价SQL层面 PREPARE stmt (int) AS SELECT * FROM t WHERE id=$1;
-- PARSE消息就是发送上面这段定义
```

## 2. BIND（绑定）

**作用：给已 PARSE 好的预备语句，填充参数，生成 Portal（游标 / 执行入口）**

- 输入：预备语句名称、参数值、结果列格式（文本 / 二进制）
- 做的事情：把参数值替换进预编译语句，**生成 Portal**（Portal 代表一次待执行的查询实例）
- 输出：命名 Portal
- ✅ 可以多次 BIND：同一个预备语句，可以绑定多组不同参数，生成多个独立 Portal
- 不做：**不运行查询、不返回数据**

```
-- 等价SQL层面：用参数绑定，还没跑
-- 对应：把 $1 = 100 绑定到 stmt，生成portal
```

## 3. EXECUTE（执行）

**作用：执行已经 BIND 完成的 Portal，返回结果集**

- 输入：Portal 名称 + 最多返回多少行（limit，0 = 全部）
- 做的事情：执行查询计划，获取数据，返回结果
- 输出：行数据、元信息
- ✅ 同一个 Portal 可以多次 EXECUTE；也可以 BIND 一次，多次 EXECUTE

> 
> 注意：Portal 默认在事务结束自动销毁

```
-- 等价SQL层面 EXECUTE stmt(100);
-- 真正去跑查询，拿结果
```

# 对比汇总表

表格

| 消息    | 核心工作                          | 操作对象            | 是否执行 SQL | 输入内容                |
| ------- | --------------------------------- | ------------------- | ------------ | ----------------------- |
| PARSE   | SQL 解析、语义分析，生成预备语句  | SQL 源码字符串      | ❌ 不执行     | SQL 文本、参数类型      |
| BIND    | 参数填充，生成 Portal（执行实例） | 已存在的预备语句    | ❌ 不执行     | 参数值、预备语句名      |
| EXECUTE | 运行 Portal，返回查询结果         | 已经绑定好的 Portal | ✅ 真正执行   | Portal 名、最大返回行数 |

# 完整链路举例

1. **PARSE**：`SELECT name FROM users WHERE uid = $1` → 后端生成预备语句 S
2. **BIND**：S + 参数`uid=123` → 生成 Portal P
3. **EXECUTE**：执行 P → 返回 uid=123 的用户

> 
> 下次再查 uid=456：**不用 PARSE，直接 BIND (S,456) → EXECUTE**

# 容易混淆的两个点

1. **PREPARE / EXECUTE（SQL 语句） vs 协议 PARSE/BIND/EXECUTE**
   - `PREPARE` SQL 语句 = 封装了协议 PARSE
   - `EXECUTE` SQL 语句 = 封装 BIND + EXECUTE 两步
   客户端驱动（JDBC、SQLx、psycopg）底层走的是协议消息。
2. 匿名语句（空名称）：PARSE 不带名字，用完自动清理，适合短期使用，很多 ORM 默认用匿名预备语句。

# 配套收尾消息（可选）

- SYNC：提交本次批次，通知后端可以执行、返回结果；
- CLOSE：关闭预备语句 / Portal，释放内存。
