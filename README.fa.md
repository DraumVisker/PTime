<div dir="rtl" align="right">

# پی‌تایم | PTime

**زمان، تاریخ و تمدن ایران؛ در ترمینال شما**

[English](https://github.com/DraumVisker/PTime/blob/main/README.md) | [فارسی](https://github.com/DraumVisker/PTime/blob/main/README.fa.md)

<img src="assets/screenshots/royal-dashboard.png" alt="تصویر واقعی داشبورد طلایی برنامه" width="720">

تصویر واقعی نسخه توسعه آزمایشی برنامه.

## امکانات

تقویم هجری شمسی، شاهنشاهی و میلادی؛ تبدیل تاریخ، محاسبه سال کبیسه، ساعت زنده تهران و UTC، پیشرفت مستقل هر سال، تم طلایی و دراکولا، تنظیمات دائمی، رابط تعاملی، تقویم شخصی، جست‌وجوی تاریخی و خروجی ماشینی. مجموعه مناسبت‌ها شامل گزیده‌ای از جشن‌های ایران باستان، رویدادهای شاهنشاهی و پیش از انقلاب است. برنامه پس از نصب بدون اینترنت کار می‌کند و تقویم قمری ندارد.

## نصب

از بخش [نسخه‌های GitHub](https://github.com/DraumVisker/PTime/releases) فایل اجرایی لینوکس و SHA256SUMS را دریافت و صحت آن را بررسی کنید. برای ساخت از سورس:

</div>

```sh
git clone https://github.com/DraumVisker/PTime.git
cd PTime
cargo install --path . --locked
# After registry publication:
cargo install persian-time --locked
```

<div dir="rtl" align="right">

نام پروژه و مخزن PTime است. نام بسته رجیستری persian-time و نام دستور و کتابخانه ptime باقی می‌ماند.

## استفاده

</div>

```sh
ptime --lang fa
ptime --theme dracula
ptime --date-only
ptime tui --lang fa
ptime history "کوروش" --lang fa
ptime search "مهرگان" --lang fa
ptime upcoming --days 365 --lang fa
ptime config set language fa
ptime config set theme royal
```

<div dir="rtl" align="right">

برای خروج از داشبورد زنده Ctrl+C را بزنید. در رابط تعاملی با h/l روز، j/k ماه و c تقویم تغییر می‌کند؛ t به امروز بازمی‌گردد و q خارج می‌شود. در حالت فارسی می‌توان با PTIME_RTL جهت نمایش را تنظیم کرد. خروجی ماشینی به‌صورت یونیکد منطقی باقی می‌ماند.

## خروجی و کتابخانه

</div>

```sh
ptime today --format json
ptime today --format csv
ptime history --format jsonl
ptime events 1405/09/30 -c solar --format xml
ptime today --format yaml
ptime today --format toml
ptime upcoming --days 365 --format ics > heritage.ics
```

<div dir="rtl" align="right">

فرمت‌های ساختاریافته برای دستورات خواندنی دارای JSON هستند؛ ICS ویژه مناسبت‌هاست. CSV امروز سه ردیف دارد. داده‌های تودرتو در CSV به صورت JSON و در TOML زیر کلید data هستند؛ مقادیر null در فیلدهای TOML حذف می‌شوند. مثال API در README انگلیسی و پوشه examples موجود است.

## دقت و محدودیت‌ها

سال شاهنشاهی در این برنامه با افزودن ۱۱۸۰ به سال شمسی محاسبه می‌شود و بازسازی تمام تقویم‌های باستانی نیست. تاریخ‌های تاریخی با دقت واقعی موجود، از جمله فقط سال، ثبت می‌شوند. تاریخ جشن‌ها قراردادی است و سنت‌های مختلف تفاوت دارند. تعطیلات کامل قانونی نیستند. اعتدال بهاری برای سال‌های ۲۰۰۵ تا ۲۰۵۰ برآورد می‌شود، نه تعیین رسمی تحویل سال. پشتیبانی ترمینال فعلاً بر لینوکس متمرکز است. برای منابع از ایرانیکا و یونسکو استفاده شده است.

## مشارکت

پیشنهاد اصلاح تاریخ را همراه منبع معتبر در Issues ثبت کنید. برای تغییرات کد، تست و Clippy را اجرا کنید. جزئیات بیشتر در README انگلیسی و فایل‌های مشارکت و امنیت موجود است.

</div>
