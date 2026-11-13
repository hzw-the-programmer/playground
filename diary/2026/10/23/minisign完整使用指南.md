# minisign 完整使用指南

minisign 是 Frank Denis（jedisct1）写的极简 Ed25519 文件签名工具，签名小、用法简单，常用于开源发行包验签，区别于复杂 GPG。

> 
> 核心：**私钥签名，公钥验签；签名文件默认 `xxx.minisig`**

## 1. 安装

```
# Debian / Ubuntu
apt install minisign
# macOS (brew)
brew install minisign
# Windows: scoop / choco 或者直接下 release 二进制
```

## 2. 生成密钥对 `-G`

```
# 默认生成：~/.minisign/minisign.key（私钥，加密保存）、minisign.pub（公钥公开）
minisign -G
```

执行后会提示设置**私钥保护密码**（非常重要，防止私钥泄露）。

自定义输出路径：

```
minisign -G -p mykey.pub -s mykey.seckey
```

> 
> ⚠️ 私钥 `.key` / `.seckey` 务必保密；`*.pub` 可以直接公开给别人用来验签。

- `-W`：**不加密私钥**（开发调试用，生产不要用！私钥裸存风险极高）

## 3. 文件签名 `-S`

最简命令：

```
minisign -Sm firmware.bin
```

- `-S`：签名模式
- `-m <file>`：待签名文件
自动生成签名文件：`firmware.bin.minisig`

指定私钥文件（不用默认 `~/.minisign/minisign.key`）：

```
minisign -Sm firmware.bin -s mykey.seckey
```

### 注释（重点区分 trusted /untrusted comment）

- `-c "xxx"`：**不受信任注释**，只是贴在签名文件头部，**不参与签名校验**，攻击者可以随便改
- `-t "xxx"`：**受信任注释**，会被签进去，验签时会校验这个内容，不可篡改（版本号、commit hash 放这里）

```
minisign -Sm firmware.bin -s mykey.seckey -c "build 2026-10" -t "v1.0.0, commit=abc123"
```

### 大文件（>1GB）加 `-H`

预先对文件哈希再签名，避免内存占用高：

```
minisign -SHm huge.iso
```

自定义签名文件名 `-x`

```
minisign -Sm firmware.bin -x firmware.sig
```

## 4. 验签 `-V`（别人拿到文件 + 签名 + 公钥）

### 方式 A：用公钥文件验签（最常用）

```
# 文件 firmware.bin + 同目录 firmware.bin.minisig
minisign -Vm firmware.bin -p mykey.pub
```

### 方式 B：直接粘贴公钥字符串（不用存 .pub 文件，很多项目这样做）

```
minisign -Vm firmware.bin -P "RWSzQI7+S6M0c4yReOwcDZ2petL8pAZsrNfkdyqr0V7j/HGafpjdKZQm"
```

> 
> 公钥字符串就是 `.pub` 文件里那一行 base64，GitHub / 发布页直接贴这个串很方便Sigstore

### 方式 C：签名文件不是默认名，指定 `-x`

```
minisign -Vm firmware.bin -x firmware.sig -p mykey.pub
```

✅ 成功输出类似：

```
Signature and comment signature verified
Trusted comment: v1.0.0, commit=abc123
```

❌ 失败直接报错：签名无效、文件被篡改、公钥不匹配

- `-q`：安静模式，只返回退出码，脚本自动化用
- `-o`：验签通过后输出原文件内容（管道场景）

## 5. 辅助常用命令

1. 从私钥重新导出公钥（丢了 pub 文件时）

```
minisign -Rs mykey.seckey -p recover.pub
```

2. 修改私钥密码 `-C`

```
minisign -Cs mykey.seckey
```

## 6. 典型完整工作流（release 发布）

```
# 1. 生成一次密钥（只做一次）
minisign -G -p release.pub -s release.sec

# 2. 打包、签名
minisign -SHm app.tar.gz -s release.sec -t "app v2.1.0"

# 3. 对外分发：app.tar.gz + app.tar.gz.minisig + release.pub

# 4. 用户验签
minisign -Vm app.tar.gz -p release.pub
```

## 7. 关键安全提醒

1. **trusted comment 才是签进去的，untrusted comment 不可信**，不要靠 `-c` 里的内容做判断
2. 公钥本身需要**带外信任**（比如从作者官网、git 仓库固定位置获取，不要随便从论坛拿）
3. minisign 没有证书、没有密钥服务器，是极简静态签名，适合软件制品，不适合身份信任链
4. 私钥一定要强密码保护，不要裸传、不要提交 git

## 8. 退出码（适合脚本）

- `0`：验签 / 签名成功
- 非 0：失败（篡改、密码错、公钥不对、文件不存在）
