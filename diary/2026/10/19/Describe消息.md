# Describe 消息（Wire Protocol `D`）

> 
> **作用：向服务端 "问元数据"**—— 不执行 SQL，只问 "这条预备语句有几个参数、各是什么类型？输出有几列、每列什么类型？"。驱动（psycopg、JDBC、pgx）靠它做自动类型推导。

## 二进制结构

```
Byte1('D')              = 0x44
Int32 len               = 6（本字段4 + 类型码1 + 名称1）
Byte1 target            = 'S' = 描述 Statement
                          'P' = 描述 Portal
String name             = 被描述的 statement/portal 名（\0 结尾）
```

对应抓包（7 字节）：

```
44 | 00 00 00 06 | 53 | 00
↑D  ↑len=6       ↑'S'  ↑name=""
```

## 两种描述对象

表格

| target            | 描述谁               | 服务端回什么                                                                    |
| ----------------- | -------------------- | ------------------------------------------------------------------------------- |
| **`S`** Statement | Parse 出来的预备语句 | `t` ParameterDescription（参数类型）+ `T` RowDescription（输出列）或 `n` NoData |
| **`P`** Portal    | Bind 出来的门户      | 只回 `T` RowDescription 或 `n` NoData（参数已绑死，不再问）                     |

## 服务端两个响应

**① `t` ParameterDescription**（11 字节）

```
74 | 00 00 00 0A | 00 01 | 00 00 00 17
↑t  ↑len=10       ↑nParams=1 ↑OID=23(int4)
```

> 
> 告诉客户端：`$1` 是 int4，你 Bind 时该传什么类型的值。

**② `T` RowDescription**（51 字节，每列 17~21 字节）

```
T | len | nFields | [name\0, tableOID, attrNo, typeOID, typeSize, typmod, fmtCode]...
```

> 
> 本例回两列：`id:int4`、`name:text`。客户端据此把 DataRow 的二进制字节翻译成正确类型。

## 典型时序（驱动自动探测）

```
C→S  P  Parse          —— 只给 SQL，不传参数类型
S→C  1  ParseComplete
C→S  D  Describe S ""   —— "你帮我看看参数和结果列"
S→C  t  ParameterDescription ($1=int4)
S→C  T  RowDescription (id:int4, name:text)
C→S  B  Bind 42         —— 现在知道该传 int4 了
C→S  E  Execute
```

## 与 Parse/Bind/Execute 的区别

表格

|            | Parse     | Bind   | Execute | **Describe**      |
| ---------- | --------- | ------ | ------- | ----------------- |
| 做什么     | 解析 SQL  | 绑参数 | 跑查询  | **问元数据**      |
| 输出       | Statement | Portal | 结果行  | **类型 / 列描述** |
| 执行 SQL？ | ❌         | ❌      | ✅       | ❌（纯查询元信息） |

## 常见坑

1. **`D` 不是数据查询**，它只回类型描述，不回任何业务行。
2. Describe **Statement** 才会回 `t`（参数描述）；Describe **Portal** 不回 `t`。
3. 如果语句不返回结果集（`INSERT/UPDATE/DELETE`），服务端回的是 `n` **NoData** 而不是 `T` RowDescription。
4. Describe 是**可选**的 —— 如果客户端在 Parse 时已经显式指定了参数 OID、且知道结果列类型，可以跳过 Describe 直接 Bind，省一个往返。
