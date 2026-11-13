# /sys/class/thermal — Linux 内核 Thermal 子系统 sysfs 接口

> 
> 内核通用 thermal 框架，给用户空间暴露**温度传感器（thermal zone）**、**冷却执行器（cooling device）**，实现温控、降频、风扇调速；**单位全部是毫摄氏度 m°C，除以 1000 才是℃**
> 链路：`sensor → thermal_zone → governor(策略) → cooling_device`

## 目录结构概览

```plaintext
/sys/class/thermal/
├── thermal_zone0/ thermal_zone1/ ...    # 测温区域（传感器）
├── cooling_device0/ cooling_device1/ ...# 冷却设备（CPU降频、风扇、GPU、DDR等）
└── ...
```

## 一、thermal_zoneX （测温区）

表格

| 文件                 | 读写 | 含义                                                                              |
| -------------------- | ---- | --------------------------------------------------------------------------------- |
| `type`               | RO   | 传感器类型：`acpitz` / `x86_pkg_temp` / `soc-thermal` / `gpu-thermal` 等          |
| `temp`               | RO   | 当前温度，**m°C**，例：`62000` = 62℃                                              |
| `mode`               | RW   | `kernel` 内核托管；`user` 用户空间接管温控                                        |
| `policy`             | RW   | 当前 governor（温控策略）                                                         |
| `available_policies` | RO   | 支持的 governor 列表                                                              |
| `trip_point_N_temp`  | RO   | 第 N 个阈值点，m°C                                                                |
| `trip_point_N_type`  | RO   | 阈值类型：`passive`(被动降频) / `active`(主动风扇) / `critical`(强制关机) / `hot` |
| `trip_point_N_hyst`  | RO   | 迟滞阈值，防止反复跳变                                                            |
| `emul_temp`          | RW   | 调试用：模拟温度注入，覆盖传感器读数                                              |
| `cdevN`              | 软链 | 绑定的 cooling_device，zone 和冷却设备的关联关系                                  |

### 常用 governor

- `step_wise`：阶梯式，最通用，到阈值逐级抬升冷却状态
- `power_allocator`：PID 功率分配，移动端 SoC 常用，多 zone 协同控功率
- `user_space`：完全交给用户态程序控制

## 二、cooling_deviceX（冷却执行器）

表格

| 文件        | 读写 | 含义                                                  |
| ----------- | ---- | ----------------------------------------------------- |
| `type`      | RO   | 类型：`Processor` / `cpufreq` / `Fan` / `devfreq-gpu` |
| `max_state` | RO   | 最大冷却档位；0 = 无冷却，数字越大冷却越强            |
| `cur_state` | RW   | 当前冷却档位，内核 / 用户态可写                       |
| `stats/`    | RO   | （CONFIG_THERMAL_STATISTICS）各档位停留时长、切换记录 |

> 
> 例子：`max_state=4`，0 = 正常，1 = 轻度降频，4 = 最大降频；Fan 一般 state 对应转速档位。

## 三、常用命令（直接抄）

```bash
# 列出所有zone
ls /sys/class/thermal/thermal_zone*

# 读温度（转成℃）
cat /sys/class/thermal/thermal_zone0/temp
echo $(( $(cat /sys/class/thermal/thermal_zone0/temp) / 1000 ))

# 看trip点
for f in /sys/class/thermal/thermal_zone0/trip_point_*_temp;do
  t=${f/_temp/_type}
  echo "$(cat $t): $(cat $f) m°C"
done

# 查看冷却设备
cat /sys/class/thermal/cooling_device0/type
cat /sys/class/thermal/cooling_device0/max_state
cat /sys/class/thermal/cooling_device0/cur_state
```

## 四、和 hwmon 的区别（容易混淆）

- `/sys/class/thermal`：**内核 thermal 框架**，带温控策略、trip、governor、冷却动作绑定；适合做节流、风扇控制逻辑
- `/sys/class/hwmon`：单纯硬件监控，只暴露传感器原始读数，不带温控策略，很多主板 / 芯片传感器同时在 hwmon 里导出

> 
> 注意：很多 x86 PC 上 `x86_pkg_temp` 在 thermal_zone，而核心温度在 hwmon。

## 五、源码入口（如果你要断点跟踪）

内核源码路径：

```plaintext
drivers/thermal/thermal_core.c      # 核心框架、zone、governor调度
drivers/thermal/sysfs.c             # sysfs 属性导出
drivers/thermal/cpu_cooling.c       # CPU cooling device（cpufreq节流）
drivers/thermal/fan_cooling.c       # 风扇 cooling device
```

注册函数：

- `thermal_zone_device_register()`
- `thermal_cooling_device_register()`

## 六、坑点

1. **单位！千万不要忘记除以 1000**，很多监控脚本踩这个坑
2. `trip_point` 只是**触发阈值定义**，真正执行动作由 governor 绑定 cooling device
3. 不是所有平台都有全部节点：嵌入式、Android、x86 裁剪差异很大
4. `mode=user` 后内核不再自动调 cur_state，必须用户程序接管
