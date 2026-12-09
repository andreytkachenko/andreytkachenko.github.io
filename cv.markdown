---
title: CV
date: 2023-11-14 17:20:00 +04:00
---

# Общие сведения

<p><a href="/uploads/cv.pdf" download style="display:inline-block;padding:8px 18px;background:#173a5e;color:#fff;text-decoration:none;border-radius:6px;font-weight:bold">&#11015; Скачать CV в формате PDF</a></p>

<img title="Me" src="/uploads/me.jpg" width="250" align="right"/>

### Ткаченко Андрей Александрович
- **Дата рождения:** 12.12.1988 (38 лет)
- **Телефон для связи:** +7 987 317 99 92
- **Email:** andrey@aidev.ru
- **Место проживания:** г. Мытищи, Российская Федерация
- **Общий стаж в разработке:** более 15 лет
- **Github:** https://github.com/andreytkachenko/
- **Образование:** высшее, специалитет
- **Иностранные языки:** Английский - Upper-Intermediate

# Образование
**Саратовский Государственный Технический Университет им. Ю.А. Гагарина**

Факультет Электронной Техники и Приборостроения

Специальность: Управление и информатика в технических системах

2007-2012гг.

# Ключевые навыки
- Rust, Python, Rescript, PostgreSQL, NLP, Computer Vision, Onnx, Speech Recognition, Kubernetes, WebAssembly, Git, Linux 

# Исследования и разработки

#### Исследование в области трекинга объектов
Исследование проводилось в ходе разработки системы детектирования ДТП 
с камер наружного наблюдения в рамках сотрудничества с компанией http://satellite-soft.ru . 
Изначально использовался переписанный мною [deep-sort](https://arxiv.org/abs/1703.07402) на 
Rust (код доступен по <https://github.com/andreytkachenko/deep-sort>), затем был разработан 
улучшенный подход в предсказании учитывающий движение автомобилей по 
кривой (квадратичной параболе) - [qtrack](https://github.com/andreytkachenko/qtrack). 

Проект завершен.

#### Исследование - дообучение языковой модели (LM) для системы разпознавания речи на базе VOSK
В рамках проекта (по заказу RingDNA) был разработан многопоточный сервер транскрипции телефонной речи 
в текст (STT) на языке Rust: речь нарезается по паузам с помощью библиотеки [VAD](https://github.com/dpirch/libfvad), 
отрезки подаются на вход [VOSK](https://github.com/alphacep/vosk-api), также разработаны биндинги к библиотекам. 
Дообучена языковая модель по представленному датасету; была также предпринята попытка дообучения акустической модели. 

Проект завершен.

#### Исследование в области применения технологий constraint programming в анализе текста
К сожалению, исследования были начаты в рамках стартапа, который не смог состояться. 
Но были проведены весьма интересные изыскания. Был выбран открытый проект и базовой 
фунциональностью [puzzle-solver](https://github.com/andreytkachenko/puzzle-solver) и доработана 
поддежка [диапазонных чисел](https://gitlab.com/bit-refined/ranges/), а также начата 
разработка по адаптации данного решателя к дереву [FST](https://en.wikipedia.org/wiki/Finite-state_transducer) которое было сгенерированно 
по списку из команд для голосового помощника. 

Проект не завершен.

#### Исследование - разработка стекового процессора на языке verilog
В рамках курсовой в университете был разработан процессор с минимальным набором инструкций [Forth](https://en.wikipedia.org/wiki/Forth_(programming_language)). 
А также компилятор с языка [Forth](https://en.wikipedia.org/wiki/Forth_(programming_language)). 

Исходный код планирую опубликовать, пока не доступен.

#### Исследование - разработка системы подавления фонового шума с массива микрофонов
Подавление шума при распознавании команды для голосового помощника методом выбора направления источника ([DOA](https://en.wikipedia.org/wiki/Direction_of_arrival)) 
и подавления сигналов пришедших из других направлений (с помощью [NMF](https://en.wikipedia.org/wiki/Non-negative_matrix_factorization) и 
[Dictionary Learning](https://en.wikipedia.org/wiki/Sparse_dictionary_learning)). 

Исходный код опубликован в составе проекта [voss](https://github.com/andreytkachenko/voss) — 
real-time обработка 6-микрофонного массива (DOA, трекинг источников, beamforming, подавление 
поздней реверберации) и полностью Rust-реализация ASR.

#### Исследование - эффективное использование алгоритмом кешей процессора
Целью данной работы было исследовать техники оптимизации и проблемы возникающие при оптимизации работы с памятью сложных алгоритмов. 
В качестве алгоритма был выбран алгоритм матричного умножения. 

Результат - [gemm](https://github.com/andreytkachenko/gemm)

#### Исследование алгоритмов лежащих в основе технологий нейросетей
Целью данной работы было детально исследовать работу различных типов слоев 
нейросетей (свертка, pooling, batch normalization etc.) и их обучение, а также различные типы оптимизаторов.

Результат - [yarnn](https://github.com/andreytkachenko/yarnn)

#### Исследование - возможность создания иерархической структуры Sparce Coding
Собственная исследовательская работа. Цель - создание алгоритмов разпознавание объектов 
на изображении (стереопаре) с высокой точность без 'черного ящика' в виде нейронной сети. 
Была проделана огромная исследовательская работа, в качестве начальной точки отсчета был взят 
алгоритм [Dictionary Learning](https://en.wikipedia.org/wiki/Sparse_dictionary_learning) и были попытки каскадировать его (аналог слоев с нейросети), 
потом была реализация идеи добавления инвариантности к трансформациям (масштаб, поворот), 
а также сделан динамический размер словаря и индексированный поиск по нему, потом изменен принцип 
обучения (хотя базовый принцип [OMP](https://en.wikipedia.org/wiki/Matching_pursuit) остался прежним, 
только отпала в небходимости в [SVD](https://en.wikipedia.org/wiki/Singular_value_decomposition) так как элементы словаря были ортогональны 
по природе - это [кватернионы](<https://ru.wikipedia.org/wiki/%D0%9A%D0%B2%D0%B0%D1%82%D0%B5%D1%80%D0%BD%D0%B8%D0%BE%D0%BD>) и их факторизация сильно упростилась). 

Наработки в рамках данного исследования не публиковал и не планирую.

#### Индексированный поиск по изображениям и сематический поиск по тексту 
Использование векторных БД типа [Milvus](<https://milvus.io/>) и [QDrant](<https://qdrant.tech/>). 
Развитие [SDK](<https://github.com/milvus-io/milvus-sdk-rust>) для [Milvus](<https://milvus.io/>). 
Разработка UI на языке [ReScript](<https://rescript-lang.org/>) + React.

#### Системная шина высокоэффективного обмена сообщениями
как между компонентами в рамках одной программы так и между приложениями с помощью Redis, RabbitMQ, Kafka или TCP(QUIC). 
Библиотека используется на нескольких проектах и эффективно организует большое количество очередей и асинхронных задач. 

Код проекта - [MessageBus](https://git.aidev.ru/andrey/messagebus), публичное демо - <https://github.com/andreytkachenko/messagebus-demo>

#### Система детектирования ДТП по камерам наружного наблюдения за дорожной обстановкой
Сервер, обрабатывающий много потоков видео (RTSP), поиск объектов на кадрах, 
трекинг объектов, детекторы различных событий/ситуаций, хранилище с функцией ротации, связь с внешней системой принятия решения.

# Проекты

#### QTrack — трекинг объектов с квадратичными траекториями
Многоцелевой трекер на Rust: линейные/квадратичные модели траекторий + венгерское назначение,
стабильные идентификаторы через окклюзии, не зависит от конкретного детектора.
<https://github.com/andreytkachenko/qtrack>

#### VACC — видео-кодеки на Rust без C
Воркспейс декодирования/кодирования видео с пятью заменяемыми бэкендами: Vulkan Video,
NVIDIA NVDEC (cuvid), VAAPI, плюс два чисто-Rust CPU-декодера (H.264 - порт ядра edge264,
H.265 - порт ядер hevc.js). Декодирование H.264/HEVC/VP9/AV1, кодирование H.264,
авто-фолбэк между бэкендами, byte-exact валидация против FFmpeg.
<https://github.com/andreytkachenko/vacc>

#### VOSS — speech-to-intent на 6-микрофонном массиве, полностью на Rust
Real-time цепочка: DOA (SRP-PHAT) → Kalman-трекинг источников → MVDR-beamforming →
подавление поздней реверберации → ASR (чисто-Rust реализация nnet3 chain, HCLG/WFST, i-vector)
→ SGL-грамматики со слот-маппингом (голосовой калькулятор). Real-time с запасом ~3x
на 4× Cortex-A7 @ 1.2 GHz (RK3229, NEON).
<https://github.com/andreytkachenko/voss>

#### HHSR (busr) — burst super-resolution на Rust + wgpu
GPU-переписывание Handheld Multi-Frame Super-Resolution: все операции над пикселями —
WGSL compute-шейдеры на Vulkan, FFT-based merge mode (в стиле Burst Photo), u16-текстуры
для RAW-бурстов, golden-тесты каждого этапа против CPU-референса (rustfft).
Исходный код пока не публикуется.

#### Другие открытые проекты
- [Similari](https://github.com/andreytkachenko/Similari) — фреймворк для высокопроизводительных real-time multi-object трекеров
- [deep-sort](https://github.com/andreytkachenko/deep-sort) — DeepSORT алгоритм на Rust
- [hnsw](https://github.com/andreytkachenko/hnsw) — векторный индекс HNSW
- [gemm](https://github.com/andreytkachenko/gemm) — матричное умножение с учетом кешей процессора
- [yarnn](https://github.com/andreytkachenko/yarnn) — исследовательский нейросетевой фреймворк
- [puzzle-solver](https://github.com/andreytkachenko/puzzle-solver) — constraint-решатель
- [cros-libva](https://github.com/andreytkachenko/cros-libva), [libde265-rust](https://github.com/andreytkachenko/libde265-rust), [openh264-rs](https://github.com/andreytkachenko/openh264-rs) — Rust-биндинги видео-кодеков (VAAPI, OpenHEVC, OpenH264)
- [rawloader](https://github.com/andreytkachenko/rawloader) — извлечение RAW-данных и метаданных из фотокамер
- [wavy](https://github.com/andreytkachenko/wavy) — асинхронная запись/воспроизведение аудио
- [viuer](https://github.com/andreytkachenko/viuer) — отображение изображений в терминале
- [milvus-sdk-rust](https://github.com/andreytkachenko/milvus-sdk-rust) — Rust SDK для Milvus

# Опыт работы

#### Ведущий разработчик
- Октябрь 2022 — по настоящее время (более 2 лет)
- Россия, [НПК "Криптонит"](https://kryptonite.ru/) - 
Проектирование и разработка системы видеоаналитики на Rust. 
Система обработки видеопотока online/offline. Детектирование объектов и событий.

#### Архитектор ПО
- Ноябрь 2018 — Октябрь 2022 (3 года 11 месяцев)
- США, [ShakaCode LLC](https://www.shakacode.com) - 
Проектирование и разработка высоконагруженных систем с большим количеством данных на Rust. 
Системы поиска и индексирования. Поиск дублирующихся данных. 
Нейросетевые технологии комьпютерного зрения и NLP.

#### Инженер-программист
- Декабрь 2015 — Сентябрь 2018 (2 года 10 месяцев)
- США, [TimelinePI Ltd.](http://www.timelinepi.com) - 
разработка существующего продукта (nodejs, postgres sql, AngularJS), разработка 
алгоритмов анализа событийно-временных данных на основе нейронных сетей.

#### Инженер-программист
- Июнь 2015 — Октябрь 2015 (5 месяцев)
- Ирландия, [Tapastreet Ltd.](https://tapastreet.com) - 
Разработка системы анализа облака хеш тегов из соц. сетей (выделение событий)

#### UI Инженер
- Август 2014 — Июнь 2015 (11 месяцев)
- Саратов, [ООО "Грид Динамикс"](https://www.griddynamics.com) - 
Разработка и поддержка проектов на AngularJS для платформы https://www.ringcentral.com/

#### Старший инженер программист
- Март 2011 — Август 2014 (3 года 6 месяцев)
- Саратов, [ООО "Опен Софт"](https://www.opensoftdev.ru) - 
Информационные технологии, системная интеграция, автоматизации технологических и бизнес-процессов предприятия, ИТ-консалтинг
Разработка и поддержка сайта http://overnightprints.com

#### Web-разработчик
- Июнь 2008 — Сентябрь 2010 (2 года 4 месяца)
- Саратов, [ООО "АйТи Акцент"](http://itaccent.ru) - 
Информационные технологии, системная интеграция, разработка программного обеспечения.
Разработка сайтов на PHP и JavaScript.

# Участие в публичных проектах
- [Helix](https://github.com/helix-editor/helix) - https://github.com/helix-editor/helix/pulls?q=author%3Aandreytkachenko
- [MilvusSDK](https://github.com/milvus-io/milvus-sdk-rust) - https://github.com/milvus-io/milvus-sdk-rust/pulls?q=author%3Aandreytkachenko

# Хобби

Сноубординг, Кайтсерфинг, Кайтбординг, Велопоходы, Конные походы, Скалолазание
