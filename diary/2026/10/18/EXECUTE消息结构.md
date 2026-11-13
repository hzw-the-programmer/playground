### Wire 二进制结构

```
Byte1('E')                # 消息类型 E = Execute
Int32 total_len           # 消息总字节长度
String portal_name        # 要执行的Portal名称（空字符串=未命名portal）
Int32 max_rows           # 最多返回多少行；0 = 返回所有行
```

- 响应：`DataRow`（多行数据）+ `CommandComplete`（成功结束）
- 异常：`ErrorResponse`
