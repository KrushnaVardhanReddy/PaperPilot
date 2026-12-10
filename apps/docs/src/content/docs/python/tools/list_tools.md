---
title: "list_tools"
description: "Python SDK reference for list_tools."
sidebar:
  order: 1
---

**Category**: Generic Tool Dispatch

### What is this tool for
**List all available PaperPilot tools with their IDs, names, descriptions, and categories.**  
Returns metadata for every registered tool in the `paperpilot` SDK, useful for dynamic discovery or building tool-calling integrations.

---

### Inputs & Outputs

```python
list_tools() -> list[ToolInfo]
```

#### Parameters
- None

#### Returns
- `list[ToolInfo]` — List of `ToolInfo` dictionaries (`id`, `name`, `description`, `category`).

---

### How to use

```python
import paperpilot

tools = paperpilot.list_tools()
for tool in tools[:5]:
    print(f"{tool['id']} ({tool['category']}): {tool['description']}")
```
