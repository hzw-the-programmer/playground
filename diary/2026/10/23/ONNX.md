# ONNX（Open Neural Network Exchange）

**ONNX 是跨框架 AI 模型的开放二进制中间表示格式（protobuf 序列化）**，核心目标：**训练用 PyTorch/TensorFlow/Paddle，导出 ONNX，再用任意 Runtime 部署到 CPU/GPU/NPU/ 嵌入式**，解除框架绑定ONNX。

## ✅ 核心结构（IR，Intermediate Representation）

一个 `.onnx` 文件 = `ModelProto`（protobuf 结构体）

1. **GraphProto（计算图，核心）**：DAG 有向无环图
   - `input` / `output`：图的输入输出张量信息（shape、dtype）
   - `node`：节点 = 算子调用，`op_type`（MatMul/Conv/Softmax 等），输入输出张量名 + 属性（kernel、stride 等）
   - `initializer`：权重、bias 常量张量（模型参数，存在图内）
2. **Opset（算子集版本，非常关键）**
不同版本算子语义有改动；导出时必须固定 opset，runtime 要支持该 opset。例如 opset17、opset21。
   - `ai.onnx`：标准神经网络算子
   - `ai.onnx.ml`：传统机器学习算子（树、归一化等）
3. 元信息：IR 版本、作者、注释、训练相关扩展（新版支持训练图）ONNX

> 
> 两种分支：
> 
> 
> - ONNX：深度模型（CV、LLM）
> - ONNX-ML：传统机器学习（XGBoost、LR 等）

## 🧩 生态（你高频会用到）

### 1. 导出器（训练框架 → ONNX）

- PyTorch：`torch.onnx.export()`
- TensorFlow：tf2onnx
- Paddle：paddle2onnx
- Ultralytics（YOLO）：自带 export ONNX

### 2. 推理 Runtime（ONNX → 跑起来）

- **ONNX Runtime（ort）**：微软官方，最常用，CPU/CUDA/TensorRT/OpenVINO/QNN 后端，Python/C API
- TensorRT：NVIDIA GPU 加速（onnx→trt engine）
- OpenVINO：Intel CPU/GPU/NPU
- TNN、MNN、NCNN、RKNN：移动端 / 瑞芯微嵌入式
- Candle：Rust ONNX 推理库（和你之前 Rust 栈匹配）

### 3. 工具链

- `onnx` 包：Python 读取、校验、修改、生成 onnx 图
- `onnxsim`：onnx-simplifier，**简化图、消除冗余节点（非常必用）**
- Netron：可视化 ONNX 结构（神器）
- onnxoptimizer：图优化、常量折叠、算子融合
- onnxruntime-gpu：GPU 推理包

## 📌 最简实操代码

### 安装

```
pip install onnx onnxruntime onnxsim
```

### ① PyTorch 导出 ONNX

```
import torch

model = torch.nn.Linear(3,2)
x = torch.randn(1,3)

torch.onnx.export(
    model,
    x,
    "linear.onnx",
    opset_version=20,
    input_names=["in"],
    output_names=["out"],
    dynamic_axes={"in":{0:"batch"}} # 动态batch
)
```

### ② 校验模型

```
import onnx
m = onnx.load("linear.onnx")
onnx.checker.check_model(m) # 合法则无报错
```

### ③ onnxsim 简化（强烈推荐）

```
onnxsim linear.onnx linear_simplified.onnx
```

### ④ ONNX Runtime 推理

```
import onnxruntime as ort
import numpy as np

sess = ort.InferenceSession("linear_simplified.onnx")
res = sess.run(["out"], {"in": np.random.randn(1,3).astype(np.float32)})
print(res)
```

## ⚠️ 高频踩坑点

1. **Opset 不匹配**：导出高 opset，老 ORT 不支持 → 算子 missing
2. 动态 shape：导出不加 dynamic_axes，输入尺寸写死，部署不灵活
3. 自定义算子：PyTorch 自定义 CUDA 算子无法直接转标准 ONNX，需要注册 CustomOp
4. 精度丢失：fp32 → fp16/int8 量化，需要校准
5. 控制流（If/Loop/Scan）：很多轻量 runtime 支持差
6. 不要把预处理（Resize、Normalize）写在 Python 代码里，尽量**打包进 ONNX 图**统一部署

## 📎 和你前面的知识联动

- Microduck（Pollen Robotics）的控制栈 / 感知模型很多是导出 ONNX + onnxruntime 做板端推理；
- minisign：你可以对`.onnx`模型文件做 minisign 签名，防止部署时模型被篡改。
