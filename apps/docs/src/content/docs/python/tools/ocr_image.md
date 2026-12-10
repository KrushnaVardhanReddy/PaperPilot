---
title: ocr_image
description: Extract text directly from PNG/JPEG images using local OCR.
---

Extracts text directly from PNG, JPEG, or other supported image bytes using local neural OCR (`rusto` / DBNet + CTC) with automatic dark-mode inversion and low-resolution upscaling.

## Signature

```python
def ocr_image(image: bytes, language: str | None = None) -> str: ...
```

## Parameters

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `image` | `bytes` | Required | Raw image bytes (PNG, JPEG, etc.). |
| `language` | `str \| None` | `None` | Optional language hint. |

## Example

```python
import paperpilot

with open("screenshot.png", "rb") as f:
    text = paperpilot.ocr_image(f.read())

print(text)
```
