### arse 消息结构（wire format）

```
Byte1('P')                # 消息类型：Parse
Int32 len                 # 整条消息字节长度
String stmt_name          # 预备语句名；空字符串 = 未命名预备语句
String query_text         # SQL文本，用$1,$2占位参数
Int16 n_param_types       # 参数类型数量
Int32[] param_type_oids   # 每个参数的类型OID，0=让数据库自动推断
```

响应：`ParseComplete`（成功）或 `ErrorResponse`（失败）
