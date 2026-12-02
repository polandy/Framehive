# 5. Extension points

Part of the [architecture](README.md).

## Current state

Implemented today:

| Extension point | Trait | Examples |
|---|---|---|
| Device source | `devices::DeviceSource` | Mount |
| Camera source | `files::Cameras` | libgphoto2 (PTP, MTP; ADR 0034) |
| Preview decoder | `previews::PreviewDecoder` | RAW (LibRaw) |
| Job kind | `jobs::Job` | Import (IMPORT-015) |

## Target design (deferred)

The full set, including what is not built:

| Extension point | Trait | Examples |
|---|---|---|
| Device source | `devices::DeviceSource` | Mount, iOS |
| Camera source | `files::Cameras` | libgphoto2 (PTP, MTP; ADR 0034) |
| Metadata format | `metadata::MetadataCodec` | XMP sidecar, embedded XMP, EXIF, IPTC-IIM |
| Preview decoder | `previews::PreviewDecoder` | Embedded JPEG, RAW (LibRaw), HEIF, video (ffmpeg), Immich thumbnails |
| Job kind | `jobs::Job` | Import (IMPORT-015); later writing XMP, hashing, faces |
| Search provider | `catalog::SearchProvider` | Full text, filters, Immich smart search, local CLIP similarity |
| Face provider | `catalog::FaceProvider` | Immich faces and people (ADR 0013), later local recognition (ONNX) |
| Export target | `export::Exporter` | JPEG/AVIF, folder, hook |
| External program | `kernel::ExternalApp` | darktable, RawTherapee, GIMP |
| Migration source | `migrate::Source` | digiKam, XMP folder, later Lightroom |

The face provider lives in a service, not in the people module, because modules never
depend on each other: the immich module provides faces, the people module consumes them.

For every extension point there is a **conformance test suite** (contract tests) that
every implementation must pass, e.g. `devices::testing::check_device_source`.
