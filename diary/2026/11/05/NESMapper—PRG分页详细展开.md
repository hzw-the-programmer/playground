# NES Mapper — PRG 分页详细展开

## 1. PRG 基础定义

**PRG = Program ROM**，存储 6502 CPU 执行的机器码、常量数据（关卡配置、文本、数值表等）。

- NES CPU（6502）是 16 位地址总线，总寻址空间 64KB：`$0000–$FFFF`
- 主机端预留给**卡带 PRG**的窗口固定是：`$8000–$FFFF`，大小 = 32KB。

> 
> 原生硬件限制：不做 Mapper 时，CPU 最多只能直接访问 32KB 程序代码。游戏 ROM 一旦超过 32KB，CPU 没有多余高位地址线去访问 ROM 后面的内容，**必须使用 Mapper 做 bank 切换**。

> 
> 区分概念：
> 
> 
> - PRG-ROM：只读，烧录在卡带 ROM 芯片，存放代码
> - PRG-RAM（卡带 SRAM，常叫 WRAM）：可读写，`$6000–$7FFF`，电池存档就放在这里，不属于 PRG-ROM，但 Mapper 同样控制它的选通。

## 2. PRG Bank 分页原理

Mapper 的核心思路：**把大容量 PRG-ROM 切分成固定大小 Bank 块；在 32KB 的 CPU 窗口里，把不同 Bank 映射到窗口**。
CPU 读写地址`$8000~$FFFF`时，**低地址位直接透传，高地址位由 Mapper 寄存器替换**。

公式：

```plaintext
ROM物理地址 = (bank_number << bank_shift) | (cpu_addr & bank_mask)
```

- `cpu_addr & bank_mask`：低位地址，不变，用来在 Bank 内部寻址
- `bank_number << bank_shift`：Mapper 寄存器输出的 Bank 编号，构成 ROM 的高位地址

### 常见 PRG Bank 粒度

表格

| Bank 大小 | 位偏移 | 掩码     | 典型 Mapper                                  |
| --------- | ------ | -------- | -------------------------------------------- |
| 32KB      | 15     | `0x7FFF` | Mapper0 (NROM)，整个窗口 1 个 Bank，不可切换 |
| 16KB      | 14     | `0x3FFF` | Mapper1(MMC1), Mapper2(UxROM)                |
| 8KB       | 13     | `0x1FFF` | Mapper4(MMC3), Mapper3                       |

> 
> 举例：16KB Bank（0x4000），mask=0x3FFF。
> CPU 地址 `$8000`，低 14bit = `$0000`。
> 如果 bank_number=2，物理 ROM 地址 = `2*0x4000 + 0x0000 = 0x8000`。
> 修改 bank_number=5，同一个 CPU 地址`$8000`，读到 ROM `5*0x4000 = 0x14000` 位置的数据。

👉 关键点：**CPU 视角地址不变，底层 ROM 物理地址被 Mapper 修改**。CPU 完全感知不到 bank 切换，只是读取到不同数据。

## 3. 两种经典窗口布局（最常用）

### 方案 A：16KB 可切换 + 固定 16KB（Mapper2 UxROM）

窗口 `$8000~$FFFF` 拆为两段各 16KB：

1. `$8000–$BFFF`：**可切换 Bank 窗口**，写 Mapper 寄存器，选择任意 16KB PRG bank 映射进来
2. `$C000–$FFFF`：**固定 Bank**，永远映射 PRG-ROM 的最后一个 16KB bank

为什么保留固定 bank？
6502 复位向量存在`$FFFC~$FFFD`，在`$C000~$FFFF`区间。复位后必须能读到入口代码。如果这个窗口也可以被随意切换，一旦切错 bank，复位向量丢失，直接死机。

> 
> 魂斗罗（Mapper2）就是这个结构。它只有 PRG 分页，没有 CHR 分页，图形用 CHR-RAM。

### 方案 B：双 8KB 可切换 + 固定 16KB（Mapper4 MMC3）

MMC3 把 32KB 窗口切为 3 段：

1. `$8000–$9FFF`：可切换 8KB PRG bank
2. `$A000–$BFFF`：可切换 8KB PRG bank
3. `$C000–$FFFF`：固定最后 16KB bank

> 
> 粒度更小，8KB 一级切换，代码分页更精细。很多大游戏（洛克人 2、忍者龙剑传）用 MMC3。

### 方案 C：MMC1（Mapper1）可配置 PRG 模式

MMC1 可以通过寄存器配置两种 PRG 分页模式：

1. **32KB 模式**：整个`$8000~$FFFF`作为单个 32KB 窗口，一次切换 32KB bank
2. **16KB 模式**：`$8000~$BFFF`可切换，`$C000~$FFFF`固定最后 bank
塞尔达初代、超级马里奥 USA 使用 MMC1，最大支持 512KB PRG。

## 4. Mapper 寄存器写入机制（PRG Bank 控制）

**重点：PRG 地址空间是 ROM，本身只读。向 `\(8000~\)FFFF 执行写操作，不会写入 ROM，被 Mapper 硬件捕获，当成命令**。

硬件流程：

1. CPU 执行 `STA $8000, #$02`，写信号 / WR 拉低，地址总线 = `0x8000`
2. Mapper 监测地址范围在`$8000~$FFFF`且写信号有效 → 拦截这个写周期
3. 不把数据送到 ROM，锁存数据到 Mapper 内部控制寄存器（bank 选择寄存器）
4. 更新 bank 编号，修改 ROM 高位地址线多路选择器
5. 后续 CPU 读`$8000~$BFFF`，ROM 高位地址使用新 bank 编号

> 
> MMC1 特殊：没有并行 5bit 寄存器，**每次写只移入 1bit，连续 5 次写，组装成完整控制字**。时序敏感，中断打断移位序列会导致寄存器损坏，早期模拟器这里 bug 极多。

## 5. PRG-RAM（卡带存档 RAM，$6000~$7FFF）

虽然不是 PRG-ROM，但和 Mapper 的 PRG 控制紧密相关：

- 地址段：`$6000~$7FFF`，8KB 窗口
- 卡带上的静态 RAM，搭配纽扣电池维持断电数据（存档）
- Mapper 负责：RAM 片选、读写使能、保护开关（写保护防止误覆盖存档）
- 不是所有 Mapper 都带 PRG-RAM；Mapper0/2 没有，MMC1/MMC3 支持。

## 6. 硬件电路层面简化模型

PRG-ROM 芯片拥有一组地址引脚 `A0~An`

- A0~A13（低 14 位）：直接连 CPU 地址总线 A0~A13，直通不变
- A14 及更高（高位地址）：**不直接连 CPU**，接到多路选择器
- 多路选择器输入：Mapper 内部 bank 寄存器输出
- Mapper 寄存器由 CPU 对 PRG 空间的写操作来修改

```plaintext
CPU地址总线A0~A13 ───────────────> PRG-ROM A0~A13
Mapper Bank寄存器 ──> 多路选择器 ─> PRG-ROM A14,A15,A16...
CPU写信号 /WR + 地址译码 → 更新Mapper Bank寄存器
```

## 7. 模拟器视角 PRG 逻辑（Rust 最小实现，仅 PRG 部分）

```rust
/// Mapper2 UxROM PRG逻辑示例
struct MapperUxROM {
    prg_bank: u8,          // 当前选中的16KB bank编号
    prg_rom: Vec<u8>,
    prg_mask: usize,      // bank内掩码 0x3FFF (16KB-1)
    bank_size: usize = 0x4000,
}

impl MapperUxROM {
    // CPU读 $8000~$FFFF
    fn cpu_read(&self, addr: u16) -> u8 {
        match addr {
            0x8000..=0xBFFF => {
                let offset = (addr & 0x3FFF) as usize;
                let base = self.prg_bank as usize * self.bank_size;
                self.prg_rom[base + offset]
            }
            0xC000..=0xFFFF => {
                // 固定最后一个16KB bank
                let last_bank = (self.prg_rom.len() / self.bank_size) - 1;
                let offset = (addr & 0x3FFF) as usize;
                let base = last_bank * self.bank_size;
                self.prg_rom[base + offset]
            }
            _ => unreachable!(),
        }
    }

    // CPU写 $8000~$FFFF，修改bank编号
    fn cpu_write(&mut self, _addr: u16, data: u8) {
        // UxROM规则：写任意$8000~$FFFF，低3bit作为bank号
        self.prg_bank = data & 0b0000_0111;
    }
}
```

## 8. 常见 PRG 相关误区

1. ❌ Bank 切换会修改 CPU 程序计数器 PC
✅ PC 不变，只是同地址读取的 ROM 数据变了。
2. ❌ PRG Bank 切换只能在关卡切换时使用
✅ 游戏运行随时可以切换。比如在画面渲染间隙动态换 bank，读取新的子例程 / 数据表。
3. ❌ 所有 Mapper 的 PRG 窗口都一样
✅ 窗口划分完全由 Mapper 硬件决定，MMC1、MMC3、UxROM 布局各不相同。
4. ❌ PRG-ROM 和 CHR-ROM 共用同一套 bank 寄存器
✅ 完全独立两套分页逻辑：PRG 由 CPU 总线控制；CHR 由 PPU 总线控制，互不干扰。

## 9. PRG 分页的工程取舍（游戏开发者当年的考量）

- 大 Bank（32KB）：切换次数少，但一次加载大量代码，内存利用率差
- 小 Bank（8KB）：粒度精细，可以只加载当前需要的代码，但是频繁切换 bank，需要小心管理 bank 状态，容易 bug
- 固定最后 bank：强制成本，但保证复位向量安全，几乎所有 Mapper 都保留这个设计
