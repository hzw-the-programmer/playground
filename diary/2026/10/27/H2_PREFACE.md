# H2_PREFACE（HTTP/2 Client Connection Preface）

就是 HTTP/2 客户端连接前缀魔串（24 字节），RFC9113（原 RFC7540）定义，很多 h2 实现里把它命名为 `H2_PREFACE` 常量。

### 文本

```plaintext
PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n
```

### Hex

```plaintext
50 52 49 20 2a 20 48 54 54 50 2f 32 2e 30 0d 0a 0d 0a 53 4d 0d 0a 0d 0a
```

```plaintext
0x505249202a20485454502f322e300d0a0d0a534d0d0a0d0a
```

### 规则

1. **客户端**：连接建立后先发这 24 字节，**紧接着必须跟一个 SETTINGS 帧（可以是空）**
2. **服务端没有这个魔串前缀**：服务端的 preface 直接就是 SETTINGS 帧，没有这串
3. 作用：协议识别、区分 HTTP/1.1，防止旧代理乱解析；收到非法 preface 直接判定 `PROTOCOL_ERROR` 连接错误

### Rust h2 crate 常量写法示例

```
pub const H2_PREFACE: &[u8] = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n";
```

### 补充

- TLS + ALPN `h2` 直连：客户端第一条数据就是这个 preface + SETTINGS
- HTTP/1.1 Upgrade（`Upgrade: h2c`）：收到 101 之后，客户端再发这个 preface
