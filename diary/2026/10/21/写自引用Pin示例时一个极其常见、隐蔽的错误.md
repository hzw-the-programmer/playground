## 我们先把问题拆开：

```rust
fn new(s: &str) -> Self {
    let mut this = Self {
        data: s.to_string(),
        ptr: ptr::null(),
        _pin: PhantomPinned,
    };
    this.ptr = this.data.as_str() as *const str; // ptr 指向 this.data，也就是局部变量 this 的内部
    this // 返回，这里发生按位 move（memcpy）！
}
```

## 发生了什么

1. `let mut this` 在**函数栈帧**上创建 `SelfRef`；
2. `this.ptr = this.data.as_str() as *const str`：`ptr` 存的是**栈上局部变量 `this.data` 的地址**；
3. `return this`：Rust 将这个 `this` **按位拷贝（memcpy）到调用方的接收位置**；
4. 拷贝之后：
   - 调用方拿到的新 `SelfRef` 有一份新的 `data`；
   - 但它的 `ptr` 仍然是**原来栈上那个已经失效的局部 `this.data` 的地址**；
   - 局部 `this` 在函数结尾被销毁；
   👉 **悬垂指针，UB**。

> 
> 重点：哪怕它后面会被 `Pin` 包裹，**这个 new 本身就已经是坏的**，在返回这一步就已经破坏自引用。
> 不是 Pin 的问题，是**构造时机 + 返回时的 move** 摧毁了指针有效性。

---

## 根源：自引用结构体不能先在栈上构造、再 move 出去

自引用的核心约束：

> 
> 一旦你在 T 内部记下指向 T 自身字段的指针，**T 就再也不能发生任何按位拷贝 / 移动**。

而上面这个 `new` 函数，构造完自引用之后，立刻就做了一次 move（return），直接踩雷。

✅ 正确思路只有两类：

1. **先分配到一个不会再移动的内存位置（堆 /pin! 固定的栈槽），再建立内部自引用**；
2. 自引用指针的赋值，必须发生在「目标内存位置已经固定、再也不会被 memcpy 搬走之后」。

---

## 修正方案 A：返回 `Pin<Box<SelfRef>>`（标准正确写法）

先 Box 分配到堆（堆对象地址固定），再设置内部指针：

```rust
use std::marker::PhantomPinned;
use std::pin::Pin;
use std::ptr;

#[derive(Debug)]
struct SelfRef {
    data: String,
    ptr: *const str,
    _pin: PhantomPinned,
}

impl SelfRef {
    pub fn new(s: &str) -> Pin<Box<SelfRef>> {
        // 1. Box::new：把结构体放到堆上，堆地址从此固定
        let mut boxed = Box::new(SelfRef {
            data: s.to_string(),
            ptr: ptr::null(),
            _pin: PhantomPinned,
        });
        // 2. ✅ 此时 boxed 里面的 SelfRef 已经在堆，不会再被 move
        //    取堆上 data 的地址，存入 ptr
        boxed.ptr = boxed.data.as_str() as *const str;

        // 3. 把 Box 包进 Pin；Box 本身可以 move（只是栈上指针），堆上本体不动
        Pin::new(boxed)
    }

    pub fn read(self: Pin<&SelfRef>) -> &str {
        unsafe { &*self.ptr }
    }
}

fn main() {
    let sr = SelfRef::new("hello");
    println!("{}", sr.as_ref().read());
}
```

这里为什么安全？

- `Box::new` 把 `SelfRef` 放到堆；
- `boxed` 是栈上持有堆指针的 Box；
- 我们在**堆对象就位之后**才填写自引用指针；
- 之后哪怕我们 `let sr2 = sr`，只是移动 `Pin<Box<...>>` 这个包装，**堆上的 SelfRef 本体地址不变**，`ptr` 一直有效。

---

## 修正方案 B：栈上 pin! 的正确构造方式

栈上版本，必须让变量先钉死在栈槽里，再建立自引用，**不能构造完再移动**：

```rust
use std::marker::PhantomPinned;
use std::pin::{pin, Pin};
use std::ptr;

#[derive(Debug)]
struct SelfRef {
    data: String,
    ptr: *const str,
    _pin: PhantomPinned,
}

impl SelfRef {
    // 不再返回 Self！而是让调用方在已经固定的位置上初始化
    pub fn init(&mut self, s: &str) {
        self.data = s.to_string();
        self.ptr = self.data.as_str() as *const str;
    }

    pub fn read(self: Pin<&SelfRef>) -> &str {
        unsafe { &*self.ptr }
    }
}

fn main() {
    // 1. pin! 在栈上开辟一个槽，并且保证这个槽不会被move
    let mut sr = pin!(SelfRef {
        data: String::new(),
        ptr: ptr::null(),
        _pin: PhantomPinned,
    });
    // 2. ✅ 栈槽已经固定，再初始化自引用
    sr.as_mut().init("hello");

    println!("{}", sr.as_ref().read());
}
```

如果你写成下面这种，依旧是错的：

```rust
// ❌ 错误示范
fn make() -> SelfRef {
    let mut x = SelfRef { data: "hi".into(), ptr: null(), _pin: PhantomPinned };
    x.ptr = x.data.as_str() as *const str;
    x // 返回，move！
}
let p = pin!(make());
```

哪怕外面包 `pin!`，`make()` 返回的时候已经发生了一次 move，指针早就坏掉了。

---

## 一个精炼的判断口诀，以后写自引用时自查

> 
> 自引用指针的写入，**必须晚于内存位置被固定**；
> 一旦自引用指针已经写好，这个 T 就绝对不能再发生按位拷贝。

刚才那个错误示例的坑，本质是：

> 
> 先在临时栈变量上建立自引用，然后通过 return 把它 move 出去；
> 自引用建立之后发生 move = 直接 UB。

---

## 顺带区分两个极易混淆的 move

1. **值的按位拷贝（memcpy move，Pin 要阻止的）**：结构体本体搬家，内部裸指针失效。
2. **Box / Pin 包装的所有权转移**：只是栈上指针换个绑定，堆上本体不动，完全无害。
