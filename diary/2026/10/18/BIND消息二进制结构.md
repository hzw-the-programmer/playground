## BIND 消息二进制结构（wire protocol）

```
Byte1('B')                 # 消息类型 B = Bind
Int32 total_len            # 整个消息字节长度
String portal_name         # 门户名称；空字符串=未命名portal
String stmt_name           # 预备语句名称（来自前面Parse）
Int16 param_format_count   # 参数格式数量
Int16[] param_formats      # 0=文本格式，1=二进制格式
Int16 param_value_count    # 参数个数
{
  Int32 value_len          # 参数值长度；-1 = NULL
  Byte[] param_data         # 参数原始数据
}
Int16 result_format_count  # 返回列的格式数量
Int16[] result_formats     # 0=文本，1=二进制
```

成功响应：`BindComplete`；失败：`ErrorResponse`
