在 PostgreSQL 扩展查询协议中，Describe 消息（前端消息类型 'D'）用于在真正执行查询前，向服务器询问某个对象（预备语句或门户）的元数据。它本身不执行查询，而是让客户端提前获知参数类型或结果集的列结构，从而正确准备后续的 Bind 与 Execute 操作。

## 消息结构与字段
Describe 消息的负载非常简单，只包含两个字段：

字段	类型	说明
描述类型	Byte1	'S' 表示描述预备语句（Statement）；'P' 表示描述门户（Portal）。
对象名称	字符串（CString）	要描述的预备语句或门户的名称。空字符串表示未命名对象。

## 两种变体的行为差异
描述类型的选择决定了服务器返回的响应内容，这是 Describe 消息最核心的机制。

### 1. 描述预备语句（'S'）
当描述类型为 'S' 时，服务器会返回：

ParameterDescription（'t'）：列出该预备语句中所有参数的数据类型 OID。这能让客户端在 Bind 阶段准确知道每个 $n 占位符应填入何种类型的值。

随后再根据查询是否返回行，返回 RowDescription（'T'）或 NoData（'n'）。

需要注意的是，当 Describe 作用于预备语句时，返回的 RowDescription 中的格式码（format code）字段始终为 0（文本格式）。这是因为此时尚未经过 Bind 步骤，最终的结果格式还未确定。

### 2. 描述门户（'P'）
当描述类型为 'P' 时，门户已经过 Bind 步骤，参数值已填入，结果格式也已由 Bind 消息指定。因此服务器只返回 RowDescription 或 NoData，不再返回 ParameterDescription。此时 RowDescription 中的格式码会反映 Bind 时指定的实际格式（0 为文本，1 为二进制）。

## 响应与流程注意事项
响应顺序与 Flush
Describe 的响应（ParameterDescription、RowDescription 或 NoData）与 Parse 的响应类似，不会立即发出。服务器会等待后续消息。如果客户端希望在发送 Describe 后立刻收到元数据，需要发送 Flush（'H'）消息强制输出缓冲区，或者发送 Sync（'S'）来结束当前扩展查询周期并获取所有挂起响应。

## 与 Simple Query 的对比
简单查询协议（Query 消息）不会返回这些细粒度的元数据消息。扩展协议将 Describe 独立出来，使得驱动或客户端可以在不执行查询的情况下，预先获知结果集的列名、类型和参数要求，这对于实现类型安全的数据库驱动或 ORM 框架至关重要。

## 错误处理
与 Parse 一样，如果 Describe 指定的对象名称不存在，服务器会返回 ErrorResponse，并进入“跳过直到 Sync”的状态。客户端必须发送 Sync 才能恢复连接的正常消息处理。
