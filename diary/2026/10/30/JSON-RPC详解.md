# JSON-RPC 详解（2.0 为主，当前事实标准）

JSON-RPC 是**无状态、轻量、传输无关**的远程过程调用协议，用 JSON 作为消息载体；它只定义消息结构，**不绑定传输层**，可以跑在 HTTP、WebSocket、TCP、IPC、管道等上面JSON-RPC。

> 
> 一句话：像调用本地函数一样，通过 JSON 报文调用远端方法；**重点是「方法名 + 参数」，而不是 REST 的资源 + HTTP Method**。

> 
> 版本：1.0 老旧；**2.0 是现在通用版本（以太坊、MCP、各种工具链都在用）**

## ✅ 核心特点

1. **传输无关**：协议只管 JSON 报文，底层随便换；HTTP 最常见，WebSocket 适合订阅推送
2. **无状态**：每一条请求自带全部信息，服务端不保存会话，方便水平扩容
3. **极简**：只有几种消息结构，没有复杂的头、schema、接口描述（规范本身不带 introspection，部分实现扩展 `rpc.describe`）
4. **跨语言**：JSON 通用，任何语言都可以写客户端 / 服务端
5. **区分普通调用 / 通知（Notification）**：通知不需要返回响应

## 📦 消息结构（JSON-RPC 2.0）

### 1. 请求 Request（带 id，需要响应）

```
{
  "jsonrpc": "2.0",
  "method": "add",
  "params": [1, 2],
  "id": 1
}
```

字段说明：

- `jsonrpc`：固定字符串 `"2.0"`，标识协议版本
- `method`：要调用的远程方法名；**`rpc.` 开头是协议保留，业务不能用**
- `params`：可选，参数；支持**数组（位置参数）**或者**对象（命名参数）**，也可以省略
  - `params: [a,b]` → 按顺序传参
  - `params: {"a":1,"b":2}` → 按名字传参
- `id`：请求标识，字符串 / 数字；**响应必须原样带回 id，用来匹配异步 / 并发请求**

### 2. 通知 Notification（不带 id，服务端不返回任何响应）

适合日志、上报、单向事件，不需要回执：

```
{
  "jsonrpc": "2.0",
  "method": "log",
  "params": {"msg": "hello"}
}
```

> 
> 关键点：**没有 id = 通知，不回复**

### 3. 成功响应 Response

```
{
  "jsonrpc": "2.0",
  "result": 3,
  "id": 1
}
```

- `result`：成功时必填，返回值；出错时**不能出现**
- `id`：和请求的 id 一致

### 4. 错误响应 Error Response

```
{
  "jsonrpc": "2.0",
  "error": {
    "code": -32601,
    "message": "Method not found",
    "data": "method name: add"
  },
  "id": 1
}
```

- `error`：出错时必填，成功时**不能出现**
- `error.code`：整数，标准错误码在 `-32768 ~ -32000` 区间
- `error.message`：简短错误描述
- `error.data`：可选，附加详情
- `id`：如果解析失败、连 id 都读不出来，填 `null`

### 5. 批量请求 Batch（数组）

一次网络包里面打包多个调用，减少往返；里面可以混合普通调用 + 通知：

```
[
  {"jsonrpc":"2.0","method":"add","params":[1,2],"id":1},
  {"jsonrpc":"2.0","method":"log","params":{"msg":"batch"}}
]
```

服务端返回**同样顺序的响应数组**；通知不会产生对应响应。

## 📋 标准错误码（2.0 规范）

表格

| code            | message          | 含义                                    |
| --------------- | ---------------- | --------------------------------------- |
| -32700          | Parse error      | JSON 解析失败，不是合法 JSON            |
| -32600          | Invalid Request  | JSON 合法，但不是合法 JSON-RPC 请求对象 |
| -32601          | Method not found | 方法不存在                              |
| -32602          | Invalid params   | 参数格式不对、缺失、校验失败            |
| -32603          | Internal error   | JSON-RPC 服务内部异常                   |
| -32099 ~ -32000 | Server error     | 留给实现自定义业务错误                  |

> 
> 业务自定义错误：建议**不要占用上面区间**，用正数或者 < -32768 的值

## 🆚 JSON-RPC vs REST（高频面试对比）

表格

| 维度     | JSON-RPC 2.0                                          | RESTful                                    |
| -------- | ----------------------------------------------------- | ------------------------------------------ |
| 核心模型 | **调用方法（动词优先）**                              | **操作资源（名词优先）**                   |
| 语义     | method 就是动作，可自定义任意动作                     | 靠 HTTP Method（GET/POST/PUT/DELETE）+ URI |
| 参数     | params 字段内，位置 / 命名参数                        | url query、path、body                      |
| 缓存     | 规范本身无缓存语义                                    | GET 天然支持缓存                           |
| 适合场景 | 命令、工具调用、区块链节点、MCP、内部服务、动作类接口 | 资源 CRUD、面向前端的开放 API              |
| 典型例子 | `eth_getBalance`、大模型工具调用                      | `GET /users/1`                             |

> 
> 注意：JSON-RPC 跑在 HTTP 上时，一般统一用 POST，**不区分 GET/POST 语义**，所有请求包体都是 JSON-RPC 对象。

## 🧪 curl 最简示例（HTTP transport）

```
curl -X POST http://127.0.0.1:8080/rpc \
-H "Content-Type: application/json" \
-d '{
  "jsonrpc":"2.0",
  "method":"add",
  "params":[10,20],
  "id":1
}'
```

## ⚠️ 常见坑与规范要点

1. **成功和错误互斥**：响应里 `result` 和 `error` 只能有一个，不能同时存在
2. 不要用 `null` 作为正常请求的 id（规范不推荐，容易和解析失败 id=null 混淆）
3. 批量请求返回数组顺序和输入顺序一一对应；通知没有响应项
4. 传输层只是载体：HTTP 只是最常用，WebSocket 长连接适合订阅、事件推送
5. 规范**没有内置接口文档、类型定义**；需要自己扩展（比如 OpenRPC 规范，用来描述 JSON-RPC 接口，类似 OpenAPI）

## 📌 典型应用场景

- 区块链节点：以太坊、BSC 等节点对外标准 JSON-RPC 接口（`eth_*`）
- MCP（Model Context Protocol）：AI 工具调用底层就是 JSON-RPC 2.0
- 内部微服务、IoT 设备指令、脚本远程调用
- WebSocket 长连接实时服务

## 📚 相关扩展

- OpenRPC：JSON-RPC 的接口描述标准，相当于 JSON-RPC 的 OpenAPI
- 库：Python `jsonrpcserver`、Go `gorilla/rpc`、Rust `jsonrpc-core`、Node `json-rpc-2.0`
