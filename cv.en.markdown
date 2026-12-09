---
title: CV
date: 2023-11-14 17:20:00 +04:00
---

# General information

<p><a href="/uploads/cv.en.pdf" download style="display:inline-block;padding:8px 18px;background:#173a5e;color:#fff;text-decoration:none;border-radius:6px;font-weight:bold">&#11015; Download CV (PDF)</a></p>

<img title="Me" src="/uploads/me.jpg" width="250" align="right"/>

### Andrey A. Tkachenko
- **Date of birth:** 12.12.1988 (38 years old)
- **Phone:** +7 987 317 99 92
- **Email:** andrey@aidev.ru
- **Residence:** Mytishchi, Russian Federation
- **Total development experience:** 15+ years
- **Github:** https://github.com/andreytkachenko/
- **Education:** higher (specialist degree)
- **Foreign languages:** English — Upper-Intermediate

# Education
**Saratov State Technical University named after Yu. A. Gagarin**

Faculty of Electronic Engineering and Instrument Making

Major: Control and Informatics in Technical Systems

2007-2012

# Key skills
- Rust, Python, Rescript, PostgreSQL, NLP, Computer Vision, Onnx, Speech Recognition, Kubernetes, WebAssembly, Git, Linux 

# Research & Development

#### Research in object tracking
The research was conducted while developing a traffic-accident detection system 
based on roadside surveillance cameras, in cooperation with http://satellite-soft.ru .
Initially I used my Rust reimplementation of [deep-sort](https://arxiv.org/abs/1703.07402) 
(code available at <https://github.com/andreytkachenko/deep-sort>), then developed 
an improved prediction approach that accounts for vehicles moving along 
a curve (quadratic parabola) - [qtrack](https://github.com/andreytkachenko/qtrack). 

Project completed.

#### Research - fine-tuning the language model (LM) of a VOSK-based speech recognition system
As part of the project (commissioned by RingDNA) I developed a multithreaded telephone speech 
to text (STT) transcription server in Rust: speech is segmented at pauses with the [VAD](https://github.com/dpirch/libfvad) library, 
segments are fed to [VOSK](https://github.com/alphacep/vosk-api), and bindings to the libraries were also developed. 
The language model was fine-tuned on the provided dataset; an attempt was also made to fine-tune the acoustic model. 

Project completed.

#### Research on applying constraint programming techniques to text analysis
Unfortunately, the research started within a startup that did not materialize. 
Still, quite interesting work was done. I took the open-source 
[puzzle-solver](https://github.com/andreytkachenko/puzzle-solver) project as a core and extended 
support for [range (interval) numbers](https://gitlab.com/bit-refined/ranges/), and started 
adapting the solver to an [FST](https://en.wikipedia.org/wiki/Finite-state_transducer) tree generated 
from a list of voice-assistant commands. 

Project not completed.

#### Research - stack processor in Verilog
As a university course project I developed a processor with a minimal instruction set of [Forth](https://en.wikipedia.org/wiki/Forth_(programming_language)). 
Plus a compiler from [Forth](https://en.wikipedia.org/wiki/Forth_(programming_language)). 

The source code is planned to be published; not available yet.

#### Research - background noise suppression from a microphone array
Noise suppression for voice-assistant command recognition via source direction selection ([DOA](https://en.wikipedia.org/wiki/Direction_of_arrival)) 
and suppression of signals arriving from other directions (using [NMF](https://en.wikipedia.org/wiki/Non-negative_matrix_factorization) and 
[Dictionary Learning](https://en.wikipedia.org/wiki/Sparse_dictionary_learning)). 

The source code has been published as part of the [voss](https://github.com/andreytkachenko/voss) project — 
real-time processing of a 6-microphone array (DOA, source tracking, beamforming, late 
reverberation suppression) and a fully Rust-based ASR implementation.

#### Research - efficient use of processor caches by algorithms
The goal of this work was to study optimization techniques and the problems that arise when optimizing memory 
access in complex algorithms. The chosen algorithm was matrix multiplication. 

Result - [gemm](https://github.com/andreytkachenko/gemm)

#### Research on the algorithms underlying neural-network technology
The goal of this work was to study in detail the operation of various 
neural-network layer types (convolution, pooling, batch normalization, etc.) and their training, as well as different types of optimizers.

Result - [yarnn](https://github.com/andreytkachenko/yarnn)

#### Research - possibility of building a hierarchical Sparse Coding structure
Independent research. Goal - to create object-recognition algorithms 
for images (stereo pairs) with high accuracy, without a 'black box' neural network. 
A large amount of research work was done; the starting point was the 
[Dictionary Learning](https://en.wikipedia.org/wiki/Sparse_dictionary_learning) algorithm, with attempts to cascade it (analog of neural-network layers), 
then the idea of adding invariance to transformations (scale, rotation) was implemented, 
the dictionary size was also made dynamic with indexed search, and then the 
learning principle was changed (the basic [OMP](https://en.wikipedia.org/wiki/Matching_pursuit) principle remained, 
but the need for [SVD](https://en.wikipedia.org/wiki/Singular_value_decomposition) disappeared, since the dictionary elements are 
orthogonal by nature - they are [quaternions](<https://en.wikipedia.org/wiki/Quaternion>), and their factorization is greatly simplified). 

No results from this research have been published and I do not plan to.

#### Indexed image search and semantic text search 
Use of vector databases such as [Milvus](<https://milvus.io/>) and [Qdrant](<https://qdrant.tech/>). 
Development of the [SDK](<https://github.com/milvus-io/milvus-sdk-rust>) for [Milvus](<https://milvus.io/>). 
UI development in [ReScript](<https://rescript-lang.org/>) + React.

#### High-efficiency system message bus
Message exchange both between components within a single program and between applications, using Redis, RabbitMQ, Kafka or TCP(QUIC). 
The library is used in several projects and efficiently organizes a large number of queues and asynchronous tasks. 

Project code - [MessageBus](https://git.aidev.ru/andrey/messagebus), public demo - <https://github.com/andreytkachenko/messagebus-demo>

#### Traffic-accident detection system for roadside surveillance cameras
A server processing multiple video streams (RTSP), object detection in frames, 
object tracking, detectors for various events/situations, storage with rotation, integration with an external decision-making system.

# Projects

#### QTrack — object tracking with quadratic trajectories
Multi-target tracker in Rust: linear/quadratic trajectory models + Hungarian assignment,
stable identities through occlusions, detector-agnostic.
<https://github.com/andreytkachenko/qtrack>

#### VACC — video codecs in Rust without C
Video encode/decode workspace with five interchangeable backends: Vulkan Video,
NVIDIA NVDEC (cuvid), VAAPI, plus two pure-Rust CPU decoders (H.264 - a port of the edge264 core,
H.265 - a port of the hevc.js core). Decodes H.264/HEVC/VP9/AV1, encodes H.264,
automatic fallback between backends, byte-exact validation against FFmpeg.
<https://github.com/andreytkachenko/vacc>

#### VOSS — speech-to-intent on a 6-microphone array, fully in Rust
Real-time pipeline: DOA (SRP-PHAT) → Kalman source tracking → MVDR beamforming →
late reverberation suppression → ASR (pure-Rust nnet3 chain, HCLG/WFST, i-vector)
→ SGL grammars with slot mapping (voice calculator). Real-time with ~3x headroom
on 4× Cortex-A7 @ 1.2 GHz (RK3229, NEON).
<https://github.com/andreytkachenko/voss>

#### HHSR (busr) — burst super-resolution in Rust + wgpu
GPU rewrite of Handheld Multi-Frame Super-Resolution: all pixel operations are
WGSL compute shaders on Vulkan, FFT-based merge mode (Burst Photo style), u16 textures
for RAW bursts, golden tests of every stage against a CPU reference (rustfft).
Source code is not published yet.

#### Other open-source projects
- [Similari](https://github.com/andreytkachenko/Similari) — a framework for high-performance real-time multi-object trackers
- [deep-sort](https://github.com/andreytkachenko/deep-sort) — the DeepSORT algorithm in Rust
- [hnsw](https://github.com/andreytkachenko/hnsw) — HNSW vector index
- [gemm](https://github.com/andreytkachenko/gemm) — matrix multiplication with processor caches in mind
- [yarnn](https://github.com/andreytkachenko/yarnn) — a research neural-network framework
- [puzzle-solver](https://github.com/andreytkachenko/puzzle-solver) — a constraint solver
- [cros-libva](https://github.com/andreytkachenko/cros-libva), [libde265-rust](https://github.com/andreytkachenko/libde265-rust), [openh264-rs](https://github.com/andreytkachenko/openh264-rs) — Rust bindings for video codecs (VAAPI, OpenHEVC, OpenH264)
- [rawloader](https://github.com/andreytkachenko/rawloader) — extracting RAW data and metadata from cameras
- [wavy](https://github.com/andreytkachenko/wavy) — asynchronous audio recording/playback
- [viuer](https://github.com/andreytkachenko/viuer) — image display in the terminal
- [milvus-sdk-rust](https://github.com/andreytkachenko/milvus-sdk-rust) — Rust SDK for Milvus

# Work experience

#### Lead Developer
- October 2022 — present (2+ years)
- Russia, [NPC "Kryptonite"](https://kryptonite.ru/) - 
Design and development of a Rust-based video analytics system. 
Online/offline video stream processing. Object and event detection.

#### Software Architect
- November 2018 — October 2022 (3 years 11 months)
- USA, [ShakaCode LLC](https://www.shakacode.com) - 
Design and development of high-load, large-data systems in Rust. 
Search and indexing systems. Duplicate data detection. 
Neural-network computer vision and NLP technologies.

#### Software Engineer
- December 2015 — September 2018 (2 years 10 months)
- USA, [TimelinePI Ltd.](http://www.timelinepi.com) - 
Development of an existing product (nodejs, postgres sql, AngularJS), development 
of algorithms for event-temporal data analysis based on neural networks.

#### Software Engineer
- June 2015 — October 2015 (5 months)
- Ireland, [Tapastreet Ltd.](https://tapastreet.com) - 
Development of a social-network hashtag-cloud analysis system (event extraction)

#### UI Engineer
- August 2014 — June 2015 (11 months)
- Saratov, [Grid Dynamics LLC](https://www.griddynamics.com) - 
Development and support of AngularJS projects for the https://www.ringcentral.com/ platform

#### Senior Software Engineer
- March 2011 — August 2014 (3 years 6 months)
- Saratov, [OpenSoft LLC](https://www.opensoftdev.ru) - 
Information technology, systems integration, automation of enterprise technological and business processes, IT consulting.
Development and support of the http://overnightprints.com website

#### Web Developer
- June 2008 — September 2010 (2 years 4 months)
- Saratov, [IT Accent LLC](http://itaccent.ru) - 
Information technology, systems integration, software development.
PHP and JavaScript website development.

# Contributions to public projects
- [Helix](https://github.com/helix-editor/helix) - https://github.com/helix-editor/helix/pulls?q=author%3Aandreytkachenko
- [MilvusSDK](https://github.com/milvus-io/milvus-sdk-rust) - https://github.com/milvus-io/milvus-sdk-rust/pulls?q=author%3Aandreytkachenko

# Hobbies

Snowboarding, kitesurfing, kiteboarding, cycling trips, horse riding, rock climbing
