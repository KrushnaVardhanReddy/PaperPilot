---
title: "run_tool"
description: "Python SDK reference for run_tool."
sidebar:
  order: 2
---

**Category**: Generic Tool Dispatch

### What is this tool for
**Execute any PaperPilot tool dynamically by its ID with a JSON parameter string.**  
Provides a uniform dispatch interface for invoking any tool by string ID, returning the JSON-serialized result.

---

### Inputs & Outputs

```python
run_tool(tool_id: str, params_json: str = "{}") -> str
```

#### Parameters
- `tool_id` *(`str`, required)*: Identifier of the tool to execute (e.g. `"info"`).
- `params_json` *(`str`, default: `"{}"`)*: JSON-encoded string of parameters for the target tool.

#### Returns
- `str` — JSON-encoded string containing the tool execution result.

---

### How to use

```python
import json
import paperpilot

result = paperpilot.run_tool(
    "info",
    json.dumps({"input": "document.pdf"}),
)
print(json.loads(result))
```
