# راهنمای کامل تنظیمات `md-snapshot` (نسخه `0.3.0`)

این راهنما تمام دکمه‌ها، تب‌ها و گزینه‌های **Compression**، **Skeleton / Signatures**، **Boilerplate Removal** و **Ignores** را همراه با مثال واقعی `قبل → بعد` توضیح می‌دهد.

> **نکته:** تمام تغییرات تنظیمات در `Compressor & Skeleton` به صورت **زنده** از کش حافظه (RAM Cache) اعمال می‌شوند و اختلاف توکن نسبت به تغییر قبلی با `Δ` در نوار پایین و بالای تب نمایش داده می‌شود (`Δ -420` یعنی کاهش، `Δ +120` یعنی افزایش).

---

## ۱. نوار بالا و خروجی (Top Toolbar & Formats)

| گزینه | کاربرد |
|---|---|
| `Open Folder` | انتخاب پوشه پروژه. تمام فایل‌ها در ابتدا **بدون تیک** باز می‌شوند تا خودت انتخاب کنی. (Drag & Drop هم پشتیبانی می‌شود.) |
| `Refresh` | بازخوانی دوباره درخت فایل از دیسک با حفظ فایل‌های تیک‌خورده فعلی. |
| `Cancel` | متوقف کردن فوری ایندکس‌کردن پوشه یا فشرده‌سازی در حال اجرا. |
| `Copy` | کپی کامل خروجی (حتی اگر پیش‌نمایش به ۴۰,۰۰۰ خط محدود شده باشد) در کلیپ‌بورد. |
| `Save` | ذخیره خروجی کامل با پسوند `.txt` / `.xml` / `.md`. |

### فرمت‌های خروجی

- **`Compact`** *(پیش‌فرض — کم‌ترین توکن)*: جداکننده‌های تک‌خطی `@f path` به‌جای هدرهای طولانی Markdown/XML. اگر خود کد شامل `@f ` باشد، پیشوند به‌صورت خودکار به `@@` و… تبدیل می‌شود.
  ```text
  @tree
  src/: main.rs, lib.rs
  @f src/main.rs
  fn main() {}
  ```

- **`Compact XML`**: تگ‌های `<f p="...">`؛ بسیار مناسب برای Claude و agentهای کدنویسی. فقط وقتی متن شامل `<`، `&` یا `]]>` باشد از `CDATA` استفاده می‌کند.
  ```xml
  <ctx>
  <t>
  src/: a.rs
  </t>
  <f p="src/a.rs">
  fn hi() {}
  </f>
  </ctx>
  ```

- **`Markdown`**: قالب خوانا برای انسان با backtick تطبیقی (اگر داخل فایل ```` ``` ```` باشد، fence بیرونی خودکار بیشتر می‌شود).
  ```markdown
  ## `src/a.rs`
  ```rust
  fn hi() {}
  ```
  ```

---

## ۲. تب‌های اصلی (Tabs)

- **`Preview`**: نمایش نهایی خروجی (virtualized تا ۴۰,۰۰۰ خط). با تیک `Split single-file view (Raw | Output)` می‌توانی یک فایل را کنار هم (`خام` در برابر `فشرده/Skeleton`) ببینی.
- **`Compressor & Skeleton`**: تمام تنظیمات کاهش توکن، Skeleton، Boilerplate و مقایسه زنده تک‌فایل.
- **`Tree`**: درخت تودرتوی خوانا از **فقط فایل‌های تیک‌خورده** (`[S]` = Skeleton، `[dup]` = تکراری).
- **`Stats & Hogs`**: درصد صرفه‌جویی، حجم قبل/بعد (KB و توکن)، نوار پرشدن کانتکست `128k` و `200k`، و لیست سنگین‌ترین فایل‌ها با دکمه‌های سریع `→Skel` / `→Full`، `Diff` و `x`.
- **`Skipped (N)`**: فایل‌های ردشده (باینری، غیر UTF-8، بزرگ‌تر از حد مجاز) و هشدارهای دسترسی/symlink.
- **`Docs (N)`**: افزودن فایل‌های راهنمای خارجی (`.md`، `.txt`، `.prompt`) مثل `rules.md` در ابتدای خروجی.
- **`Ignores`**: مدیریت لیست پوشه‌ها و فایل‌های نادیده‌گرفته‌شده.

---

## ۳. پنل چپ (File Tree Controls)

| گزینه | توضیح و مثال |
|---|---|
| `All` | تیک زدن تمام فایل‌های غیر-ignored قابل مشاهده. |
| `None` | برداشتن تمام تیک‌ها و پاک کردن خروجی. |
| `Exp` / `Col` | باز کردن یا بستن تمام زیرپوشه‌ها. |
| `Sel→F` | تبدیل حالت تمام فایل‌های تیک‌خورده به **Full** (`[F]` — کد کامل با فشرده‌سازی). |
| `Sel→S` | تبدیل حالت تمام فایل‌های تیک‌خورده به **Skeleton** (`[S]` — فقط امضا و ساختار). |
| `.gitignore` *(پیش‌فرض: خاموش)* | اعمال قوانین فایل‌های `.gitignore` تودرتو. فایل‌های دات‌فایل مثل `.env` تا وقتی صریحاً ignore نشده باشند مخفی نمی‌شوند. |
| `Show ign` *(پیش‌فرض: خاموش)* | نمایش پوشه‌ها/فایل‌های ignore‌شده با رنگ خاکستری و برچسب دلیل (مثلاً `node_modules/ [ignored dir]`) **بدون** پیمایش داخل پوشه‌های سنگین. |
| `Skip tests` *(پیش‌فرض: خاموش)* | مخفی کردن فایل‌ها و پوشه‌های تست (`*.test.*`, `*.spec.*`, `*_test.go`, `*_test.rs`, `*_test.py`, `test_*.py`, `*.snap`, `__tests__/`, `__mocks__/`). |
| `Search...` | فیلتر زنده روی نام فایل یا مسیر نسبی؛ پوشه‌های والد منطبق خودکار باز می‌شوند. |
| دکمه `[F]` / `[S]` کنار هر ردیف | تغییر حالت همان فایل یا کل زیرمجموعه یک پوشه بین Full و Skeleton. |

> **نکته رنگ توکن‌ها در درخت:** خاکستری (<۱.۵k)، زرد (۱.۵k تا ۵k)، قرمز/صورتی (۵k+ توکن).

---

## ۴. بخش `Compression Pipeline`

### پروفایل‌های آماده

| پروفایل | وضعیت | کاربرد |
|---|---|---|
| `Raw` | همه خاموش | مقایسه دقیق یا دیباگ شماره خط‌ها و کامنت‌ها. |
| `Lean` *(پیش‌فرض)* | حذف کامنت، `Max 1` خط خالی، `Tab`، تاکردن blob/array، minify JSON، dedup فایل و هدر لایسنس، درخت فشرده | تعادل عالی بین کاهش توکن و خوانایی کامل کد. |
| `Aggressive` | `Lean` + حذف تمام خطوط خالی، حذف indent زبان‌های brace‌دار، حذف import/test، minify علائم و CSS/HTML/XML، dedup بلوک‌های تکراری و کوتاه‌سازی مسیر | فشرده‌سازی سنگین برای پروژه‌های متوسط و بزرگ. |
| `Extreme` | `Aggressive` + چسباندن خطوط (`Join lines`) + حذف debug logها | کوچک‌ترین خروجی ممکن برای کد کامل. |

---

### `Blanks` (خطوط خالی)

- **`Keep`**: حفظ تمام خطوط خالی.
- **`Max 1`** *(پیش‌فرض)*: تبدیل ۲ یا چند خط خالی پشت سر هم به ۱ خط خالی.
- **`Remove`**: حذف کامل تمام خطوط خالی.

```rust
// Keep          // Max 1       // Remove
fn a() {}        fn a() {}      fn a() {}
                                fn b() {}
                 fn b() {}
fn b() {}
```

### `Indent` (فاصله ابتدای خطوط)

- **`Keep`**: بدون تغییر.
- **`2sp`**: تبدیل تورفتگی ۴ فاصله‌ای به ۲ فاصله (روی Python، YAML و Makefile اعمال نمی‌شود).
- **`Tab`** *(پیش‌فرض)*: تبدیل هر سطح تورفتگی (۲ یا ۴ فاصله) به `\t`.
- **`Strip`**: حذف کامل تورفتگی در زبان‌های brace‌دار (Rust, Go, C, C++, C#, JS, TS, PHP, Java, Kotlin, Swift, Dart, Zig, Scala, CSS, JSON). **روی Python، YAML، Makefile، Sass و… هیچ‌وقت اعمال نمی‌شود.**

```rust
// قبل (4 spaces)         // Tab                 // Strip
if ok {                   if ok {              if ok {
    run();                \trun();             run();
}                         }                    }
```

---

### تیک‌های Compression (تمام ۱۷ گزینه)

#### 1. `Strip comments` *(پیش‌فرض: روشن در Lean)*
حذف کامنت‌ها با lexer زبان‌محور. رشته‌ها، URLها (`"https://..."`)، اتریبیوت‌های Rust (`#[derive]`) و PHP (`#[Route]`) و هدینگ‌های Markdown (`# Title`) دست‌نخورده می‌مانند.
```rust
// قبل
let url = "https://example.com"; // helper note
// بعد
let url = "https://example.com";
```

#### 2. `Keep doc comments` *(پیش‌فرض: خاموش در Lean — فقط وقتی `Strip comments` روشن است)*
مستندات `///`، `//!`، `/** ... */` و docstringهای Python را نگه می‌دارد و فقط کامنت‌های عادی را حذف می‌کند.
```rust
// قبل
/// Returns user balance
// temporary hack
pub fn balance() -> u64 { 0 }
// بعد
/// Returns user balance
pub fn balance() -> u64 { 0 }
```

#### 3. `Strip imports/use/#include` *(پیش‌فرض: خاموش در Lean)*
حذف خطوط `import`، `use`، `using` و `#include` در حالت Full (مثل `pub use` در Rust یا `export` در JS/TS دست نمی‌خورد؛ فقط `use ` ساده حذف می‌شود).
```ts
// قبل
import { useState } from 'react';
export function Counter() { return useState(0); }
// بعد
export function Counter() { return useState(0); }
```

#### 4. `Strip test blocks` *(پیش‌فرض: خاموش در Lean)*
حذف بلوک‌های تست داخل فایل سورس:
- **Rust**: `#[cfg(test)]`, `#[test]`, `#[tokio::test]`, `#[async_std::test]`
- **Go**: `func Test*`, `func Benchmark*`, `func Fuzz*`, `func Example*`
- **Python**: `def test_*`, `async def test_*`, `class Test*`
- **JS/TS**: `describe(...)`, `it(...)`, `test(...)`
- **C/C++**: `TEST(...)`, `TEST_F(...)`, `TEST_P(...)`, `TEST_CASE(...)`
- **C#**: `[Test]`, `[Fact]`, `[Theory]`
- **PHP**: `function test*`, `#[Test]`

#### 5. `Strip debug logs` *(پیش‌فرض: خاموش)*
حذف لاگ‌های دیباگ رایج: `console.log/debug/trace`، `dbg!`، `log::trace!/debug!`، `tracing::trace!/debug!`، `logging.debug`، `logger.debug`، `log.Printf/Println`، `var_dump`، `error_log`، `Debug.WriteLine`، `Trace.WriteLine`.
```ts
// قبل
console.debug("user=", user);
return user.id;
// بعد
return user.id;
```

#### 6. `Fold base64 / SVG blobs` *(پیش‌فرض: روشن در Lean)*
کوتاه کردن `data:...;base64,...` (بیش از ۶۴ کاراکتر)، مسیرهای عددی SVG `<path d="...">` (بیش از ۱۰۰ کاراکتر) و رشته‌های بلند بدون فاصله (>۱۸۰ کاراکتر).
```html
<!-- قبل -->
<img src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAA..."/>
<!-- بعد -->
<img src="data:image/png;base64,[...4200c]"/>
```

#### 7. `Collapse long arrays` *(پیش‌فرض: روشن در Lean)*
آرایه‌های خالص از مقادیر ساده (عدد، رشته کوتاه، `true/false/null/None`) با **۱۶ آیتم یا بیشتر** و طول بالای ۱۴۰ کاراکتر را خلاصه می‌کند.
```js
// قبل
const table = [0, 1, 2, 3, 4, 5, ..., 255];
// بعد
const table = [0,1,2,...+252];
```

#### 8. `Minify punctuation` *(پیش‌فرض: خاموش در Lean)*
حذف فاصله‌های اضافی دور عملگرها و علائم (`=`, `,`, `;`, `{`, `}`, `(`, `)`, `+`, `-`, `:`, …) خارج از رشته‌ها و کامنت‌ها. خطوط `#preprocessor` در C/C++ و فاصله‌های `calc(...)` در CSS کاملاً حفظ می‌شوند.
```js
// قبل
let total = a + b * (c - 1);
// بعد
let total=a+b*(c-1);
```

#### 9. `Join lines (brace langs)` *(پیش‌فرض: خاموش در Lean)*
چسباندن خطوط متوالی تا عرض حدود ۲۲۰ کاراکتر برای حذف توکن‌های newline. به‌صورت خودکار روی Python، Go (به خاطر ASI)، YAML، Shell، خطوط `#preprocessor` و خطوط دارای کامنت `//` اعمال **نمی‌شود**.
```rust
// قبل
let a = 1;
let b = 2;
return a + b;
// بعد
let a=1;let b=2;return a+b;
```

#### 10. `Minify JSON` *(پیش‌فرض: روشن در Lean)*
حذف فاصله‌ها و خطوط اضافه از فایل‌های `.json` (محتوای داخل `"..."` حفظ می‌شود).
```json
// قبل
{
  "name": "app",
  "ok": true
}
// بعد
{"name":"app","ok":true}
```

#### 11. `Minify CSS/HTML/XML` *(پیش‌فرض: خاموش در Lean)*
فشرده‌سازی CSS (با حفظ فاصله داخل `calc(...)`) و حذف فاصله بین تگ‌های HTML/XML (محتوای `<pre>`, `<textarea>`, `<script>` حفظ می‌شود).
```css
/* قبل */
.btn {
  color: red;
  padding: 4px;
}
/* بعد */
.btn{color:red;padding:4px;}
```

#### 12. `SHA-256 file dedup` *(پیش‌فرض: روشن در Lean)*
پس از فشرده‌سازی، اگر دو فایل محتوای یکسان داشته باشند، دومی فقط با یک اشاره‌گر کوتاه جایگزین می‌شود.
```text
@d b/utils.rs=a/utils.rs
```

#### 13. `Dedup license headers` *(پیش‌فرض: روشن در Lean)*
وقتی `Strip comments` **خاموش** است، هدرهای کپی‌رایت/لایسنس تکراری (حداقل ۲ فایل) فقط یک بار با `@l1` نوشته می‌شوند و در بقیه فایل‌ها با `[l1]` ارجاع داده می‌شوند.

#### 14. `Dedup repeated blocks` *(پیش‌فرض: خاموش در Lean)*
بلوک‌های ۴ خطی تکراری (حداقل ۱۲۰ کاراکتر) که در ۲ فایل یا بیشتر تکرار شده‌اند را فقط وقتی که **واقعاً باعث کاهش توکن** شود با `[b1]` جایگزین می‌کند.

#### 15. `Abbreviate dir paths` *(پیش‌فرض: خاموش در Lean)*
نام مسیر پوشه‌های بلند و تکراری (حداقل ۲ فایل) را در فرمت‌های `Compact` و `Compact XML` به alias کوتاه (`$a`, `$b`) تبدیل می‌کند — فقط در صورتی که سود خالص توکن مثبت باشد.
```text
@p $a=src/components/features/auth
@f $a/Login.tsx
@f $a/Register.tsx
```

#### 16. `Compact grouped tree` *(پیش‌فرض: روشن در Lean)*
فایل‌های هم‌پوشه را در یک خط گروه‌بندی می‌کند (حدود ۶۰ تا ۷۵٪ صرفه‌جویی در بخش درخت).
```text
// معمولی                      // Compact
├── src/ui/chips.rs             src/ui/: chips.rs, file_tree.rs*, theme.rs
├── src/ui/file_tree.rs [S]
└── src/ui/theme.rs
```

#### 17. `Include skipped list` *(پیش‌فرض: خاموش)*
در صورت روشن بودن، لیست فایل‌های ردشده را هم انتهای خروجی اضافه می‌کند. پیش‌فرض خاموش است تا توکن نسوزاند.

### محدودیت‌ها و حالت پیش‌فرض

- **`Max file (KB)`** *(پیش‌فرض: `512 KB`)*: رد کردن فایل‌های بزرگ‌تر از این مقدار برای جلوگیری از مصرف رم/توکن ناگهانی.
- **`Max output (MB)`** *(پیش‌فرض: `10 MB`)*: سقف ایمنی کل خروجی.
- **`Default new file`**: تعیین اینکه فایل‌های پوشه جدید با برچسب `Full` (`[F]`) باز شوند یا `Skeleton` (`[S]`).

---

## ۵. بخش `Skeleton / Signatures Extractor`

حالت **Skeleton** بدنه توابع را حذف می‌کند و فقط نقشه/امضا/انواع را نگه می‌دارد (معمولاً **۷۰٪ تا ۹۵٪** کاهش توکن). اگر خروجی Skeleton از متن اصلی بزرگ‌تر شود، برنامه خودکار متن اصلی را برمی‌گرداند.

**زبان‌های پشتیبانی‌شده:** Python، Go، Rust، C، C++، C#، JavaScript، TypeScript، PHP، Java، Kotlin، Swift، Dart، Zig، Scala، Markdown (فقط headingها)، JSON (schema فشرده)، SQL (فقط DDL)، TOML/YAML/INI، CSS (فقط سلکتورها و `--var`)، Vue/Svelte و HTML/XML.

### پروفایل‌های Skeleton

- **`Detailed`**: همه‌ی آیتم‌ها (public + private)، import، دکوراتور، داک، فیلدها، ثابت‌ها، جنریک، مقادیر پیش‌فرض و `Call/err flow hints`.
- **`API Only`** *(پیش‌فرض)*: فقط `Public/Export`، نگه داشتن types/fields/consts/functions/impls/namespaces، inline کردن struct و enum، حذف import/docs/attrs/defaults.
- **`Ultra Map`**: کوچک‌ترین حالت — فقط انواع و امضای توابع `Public/Export`، بدون فیلدها، بدون اسم پارامتر، بدون جنریک/modifier و بدون `;`.

### `Visibility`

- **`All`**: نمایش هم public و هم private.
- **`Public/Export`** *(پیش‌فرض)*:
  - Rust: `pub` / `pub(...)`
  - Go: حروف اول بزرگ (`Handle` می‌ماند، `helper` حذف می‌شود)
  - JS/TS: در سطح فایل فقط `export`؛ داخل کلاس `private` و `#`/`_` حذف می‌شوند
  - C/C++: در فایل `static` حذف می‌شود؛ داخل کلاس فقط بخش `public:` می‌ماند
  - PHP: کلاس‌ها و توابع سطح بالا همه public هستند؛ داخل کلاس فقط `public` (یا بدون modifier) می‌ماند
  - C#/Java/Kotlin/Swift/Dart: `public` / `protected` می‌ماند و `private` حذف می‌شود
  - Python: نام‌های بدون `_` به‌علاوه متدهای dunder مثل `__init__` می‌مانند

### `Body`

- **`Drop (;)`** *(پیش‌فرض)*: `pub fn save(x:i32)->bool;` (در Python: `: ...`)
- **`Ultra`**: حتی `;` یا `: ...` هم حذف می‌شود: `pub fn save(x:i32)->bool`
- **`Preview` + اسلایدر `1L..10L`**: نگه داشتن N خط اول بدنه هر تابع:
  ```rust
  pub fn pay(x:i32){if x<=0 {return Err(Bad);} ...}
  ```

### تمام ۲۱ تیک Skeleton

| گزینه | پیش‌فرض (`API Only`) | مثال `روشن` در برابر `خاموش` |
|---|---|---|
| `Keep types/classes/structs` | روشن | نگهداری `struct`, `class`, `enum`, `interface`, `trait`, `type`, `typedef` |
| `Keep fields/properties/variants` | روشن | روشن: `struct User{id:u64,name:String}` / خاموش: `struct User` |
| `Keep functions/methods` | روشن | خاموش: فقط مدل‌ها و انواع می‌مانند |
| `Keep impl/extensions` | روشن | نگهداری `impl User { ... }` (Rust) و `extension` (Swift) |
| `Keep constants/#define` | روشن | نگهداری `const`, `static`, `#define`, `#pragma` و ثابت‌های سطح ماژول Python |
| `Keep mod/namespace/pkg` | روشن | خاموش: حذف wrapper و مسطح کردن آیتم‌ها |
| `Keep imports/#include` | خاموش | نگهداری خطوط `import`/`use`/`#include` داخل Skeleton |
| `Keep attrs/decorators` | خاموش | `#[derive(Debug)]`, `#[Route]`, `[ApiController]`, `@dataclass` |
| `Keep doc comments` | خاموش | نگهداری `///`, `//!`, `/** ... */` بالای امضاها |
| `Keep tests in skeleton` | خاموش | خاموش: حذف تست‌ها قبل از استخراج Skeleton |
| `Keep param names` | روشن | خاموش: `fn fetch(user_id:u64, limit:usize)` → `fn fetch(u64,usize)` |
| `Keep param types` | روشن | خاموش: `def save(user:User, dry:bool)` → `def save(user,dry)` |
| `Keep return types` | روشن | خاموش: `pub fn load(id:u64)->Result<User,Err>;` → `pub fn load(id:u64);` |
| `Keep generics / where` | روشن | خاموش: `fn map<T:Clone>(x:T) where T:Send;` → `fn map(x:T);` |
| `Keep default values` | خاموش | روشن: `def run(timeout:int=30)` / خاموش: `def run(timeout:int)` |
| `Keep modifiers` | روشن | خاموش: حذف `async`, `unsafe`, `virtual`, `override`, `final`, `readonly`, `inline`, `constexpr`, `static`, `abstract`, `internal` و تبدیل `pub(crate)` به `pub` |
| `Call/err flow hints` | خاموش | `pub fn checkout(id:u64); // ->db.get,charge,log\|err\|await` |
| `1-line signatures` | روشن | جمع کردن امضاهای چندخطی روی یک خط |
| `Inline structs/classes` | روشن | `struct User{id: u64,name: String}` (وقتی زیر ۲۴۰ کاراکتر باشد) |
| `Inline enums` | روشن | `enum Role{Admin,User,Guest}` |
| `Drop empty impl/ns` | روشن | حذف `impl` یا `namespace`هایی که بعد از فیلتر خالی شده‌اند |

---

## ۶. بخش `Boilerplate Removal` (تمام ۱۱ گزینه پیش‌فرض خاموش)

تمام این گزینه‌ها **فقط با انتخاب خودت** فعال می‌شوند و با `All OFF` / `All ON` می‌توانی همه را یک‌جا تغییر بدهی.

| گزینه | زبان | مثال `قبل → بعد` |
|---|---|---|
| `Divider lines (// ===)` | همه | `// ==========` / `# ----------` → حذف (به `# Heading`، `///` و `#[attr]` دست نمی‌زند) |
| `C/C++ include guards` | C / C++ | `#ifndef APP_H` / `#define APP_H` / `int run();` / `#endif` → `int run();` *(فقط وقتی `#endif` انتهای فایل باشد)* |
| `Go fold if err != nil` | Go | `if err != nil {\n    return nil, err\n}` → `if err!=nil{ret nil,err}` *(اگر `else` داشته باشد دست نمی‌زند)* |
| `Rust trivial impls` | Rust | بلوک‌های کوتاه (≤۲۵ خط) مثل `impl Default / Debug / Display / From / Into / TryFrom / AsRef / Deref / Error` → `impl Default for Cfg{/*...*/}` |
| `Rust extern crate` | Rust | `extern crate serde;` → حذف |
| `PHP strict_types` | PHP | `declare(strict_types=1);` → حذف |
| `OOP getters/setters` | Java, C#, PHP, JS, TS, Kotlin, Dart, C++ | `public String getName() { return this.name; }` → حذف *(اگر منطق/شرط داخلش باشد حفظ می‌شود)* |
| `OOP trivial ctors` | JS, TS, PHP | `constructor(a, b) { this.a = a; this.b = b; }` → `constructor(a, b){/*assign*/}` *(امضا حفظ می‌شود)* |
| `JS directives/barrels` | JS / TS | حذف `'use strict'`, `'use client'`, `'use server'` و تبدیل فایل‌های خالص `export * from './a';` به `reexports: ./a, ./b` |
| `Python __main__ guard` | Python | حذف کل بلوک `if __name__ == "__main__": ...` |
| `Python trivial __init__` | Python | `def __init__(self, x, y):\n    self.x = x\n    self.y = y` → `def __init__(self, x, y):\n    ...` |

---

## ۷. تب `Ignores`

- **`Fast-skip binary extensions`** *(پیش‌فرض: روشن)*: فایل‌های باینری (تصویر، ویدئو، صدا، آرشیو، exe/dll/so، فونت، PDF، دیتابیس، وزن‌های ML مثل `.safetensors`/`.gguf`) حتی **باز هم نمی‌شوند**.
- **`Ignored Directories / Globs`**: پشتیبانی از دات‌فولدر (`.next`، `.venv`)، wildcard (`cmake-build-*`, `bazel-*`, `*.egg-info`) و مسیرهای تودرتو (`bootstrap/cache`, `wwwroot/lib`). پوشه `src/bin` در پروژه‌های Rust/Go از قانون ساده `bin` محافظت می‌شود.
- **`Ignored Files / Lockfiles / Globs`**: پیش‌فرض شامل lockfileها (`Cargo.lock`, `package-lock.json`, `pnpm-lock.yaml`, `yarn.lock`, `uv.lock`, `poetry.lock`, `composer.lock`, `go.sum`, …)، فایل‌های `*.min.*`, `*.map`, `*.generated.*`, `Thumbs.db` و `.DS_Store`.
- **`Reset Defaults`**: برگرداندن لیست ignore به مقادیر پیش‌فرض کامل برنامه.

---

## ۸. ترکیب‌های پیشنهادی سریع

1. **دیباگ یک باگ مشخص (حداکثر دقت):**
   - فقط ۲ تا ۵ فایل مرتبط را `[F]` تیک بزن.
   - فرمت: `Compact` یا `Compact XML` (برای Claude).
   - پروفایل: `Lean` (اگر شماره خط دقیق می‌خواهی: `Raw`).
2. **معرفی کل معماری پروژه با کم‌ترین توکن:**
   - همه فایل‌های سورس را تیک بزن و `Sel→S` بزن.
   - Skeleton: `API Only` + روشن کردن `Call/err flow hints`.
   - فقط ۱ یا ۲ فایل هسته‌ای را دوباره `[F]` کن.
3. **پروژه خیلی بزرگ (رسیدن به حداقل توکن مطلق):**
   - فرمت: `Compact` + روشن کردن `Abbreviate dir paths`.
   - Compression: `Aggressive` یا `Extreme`.
   - Skeleton: `Ultra Map` برای فایل‌های فرعی.
   - Boilerplate: گزینه‌های زبان پروژه‌ت را روشن کن.
   - در تب `Stats & Hogs` فایل‌هایی که بیش از ۱۵٪ کل توکن را خورده‌اند با `→Skel` یا `x` کنترل کن.

---

## ۹. محل ذخیره تنظیمات و لاگ خطا

- **تنظیمات (`settings.conf`):**
  - Windows: `%APPDATA%\md-snapshot\settings.conf`
  - macOS: `~/Library/Application Support/md-snapshot/settings.conf`
  - Linux: `~/.config/md-snapshot/settings.conf` (یا `$XDG_CONFIG_HOME/md-snapshot/settings.conf`)
- **لاگ کرش احتمالی:** داخل پوشه temp سیستم با نام `md-snapshot-crash.log` (هنگام خطای غیرمنتظره پنجره پیام خطا هم نمایش داده می‌شود).