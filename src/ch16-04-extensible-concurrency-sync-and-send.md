<a id="extensible-concurrency-with-the-sync-and-send-traits"></a>
<a id="extensible-concurrency-with-the-send-and-sync-traits"></a>

## 使用 `Send` 和 `Sync` trait 的可扩展并发

[ch16-04-extensible-concurrency-sync-and-send.md](https://github.com/rust-lang/book/blob/9bd32402af8d3103302650895ec9d129ebfa47e1/src/ch16-04-extensible-concurrency-sync-and-send.md)

Rust 的并发模型中一个有趣的方面是：我们之前讨论的几乎所有内容，都属于标准库，而不是语言本身的内容。处理并发的方案并不受标准库或语言所限：我们可以编写自己的或使用他人编写的并发特性。

然而，有一些关键的并发概念是内嵌于语言本身而非标准库的，其中就包括 `std::marker` 的 `Send` 和 `Sync` trait。

<a id="allowing-transference-of-ownership-between-threads-with-send"></a>

### 在线程间转移所有权

`Send` 是一个标记 trait。如果一个类型实现了 `Send`，就可以安全地把这个类型的值的所有权转移给另一个线程。Rust 中几乎所有的类型都实现了 `Send`，不过也有例外，比如 `Rc<T>`。想象一下，如果我们克隆一个 `Rc<T>`，再把克隆出来的值移到另一个线程，两个线程就可能同时更新同一个引用计数。`Rc<T>` 专为单线程场景设计，因而省去了保证引用计数线程安全所需的性能开销。

因此，Rust 类型系统和 trait 约束确保永远也不会意外的将不安全的 `Rc<T>` 在线程间发送。当尝试在示例 16-14 中这么做的时候，会得到错误 `the trait Send is not implemented for Rc<Mutex<i32>>`。而使用实现了 `Send` 的 `Arc<T>` 时，代码就能成功编译。

任何完全由 `Send` 的类型组成的类型也会自动被标记为 `Send`。几乎所有基本类型都是 `Send` 的，除了第二十章将会讨论的裸指针（raw pointer）。

<a id="allowing-access-from-multiple-threads-with-sync"></a>

### 多线程访问

如果一个类型实现了标记 trait `Sync`，多个线程就能安全地共享这个类型的值的引用。更准确地说，对于任意类型 `T`，当且仅当 `&T` 实现了 `Send` 时，`T` 才实现了 `Sync`。也就是说，我们可以安全地把指向这个值的共享引用发送给另一个线程。和 `Send` 类似，大多数基本类型都实现了 `Sync`。如果一个类型的所有字段都实现了 `Sync`，通常它也会自动实现 `Sync`。

智能指针 `Rc<T>` 也没有实现 `Sync`，原因和它没有实现 `Send` 时一样。`RefCell<T>`（第十五章讨论过）和相关的 `Cell<T>` 系列类型也没有实现 `Sync`。`RefCell<T>` 在运行时进行的借用检查不是线程安全的。`Mutex<T>` 实现了 `Sync`，正如[“给 `Mutex<T>` 共享访问”][shared-access]中讲到的，它可以用来在多线程间共享访问。

### 手动实现 `Send` 和 `Sync` 是不安全的

通常并不需要手动实现 `Send` 和 `Sync` trait，因为完全由实现了 `Send` 和 `Sync` 的类型组成的类型，也会自动实现 `Send` 和 `Sync`。因为它们是标记 trait，甚至都不需要实现任何方法。它们只是用来强制执行与并发有关的不变性。

手动实现这些 trait 需要编写 unsafe Rust 代码。第二十章会讲到如何使用 unsafe Rust；目前更重要的是，要知道如果构建新的并发类型，而它又不是完全由实现了 `Send` 和 `Sync` 的部分组成，就需要认真思考，以维持其安全保证。[“The Rustonomicon”][nomicon] 中有更多关于这些保证以及如何维持它们的信息。

## 总结

这不会是本书最后一个出现并发的章节：下一章我们会专注于异步编程，并且第二十一章的项目会在更现实的场景中使用这些概念，而不像本章中讨论的这些小例子。

正如之前提到的，因为 Rust 本身很少有处理并发的部分内容，有很多的并发方案都由 crate 实现。它们比标准库要发展的更快；请在网上搜索当前最新的用于多线程场景的 crate。

Rust 提供了用于消息传递的信道，和像 `Mutex<T>` 和 `Arc<T>` 这样可以安全的用于并发上下文的智能指针。类型系统和借用检查器会确保这些场景中的代码不会出现数据竞争和无效的引用。一旦代码可以编译了，我们就可以坚信这些代码可以正确地运行于多线程环境，而不会出现其他语言中经常出现的那些难以追踪的 bug。并发编程不再是什么可怕的概念：无所畏惧地并发起来吧！

[shared-access]: ch16-03-shared-state.html#给-mutext-共享访问
[nomicon]: https://doc.rust-lang.org/nomicon/index.html
