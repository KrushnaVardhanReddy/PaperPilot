# Week 31: Multi-Format Ingestion & LangChain `PaperPilotLoader`

**Theme:** Unified Document-to-Markdown for AI Pipelines  
**Tools Featured:** `pdf-to-markdown`, `office to-markdown`, `PaperPilotLoader` (CLI, REST & LangChain)  
**Target Audience:** AI Engineers, LangChain Developers, Knowledge Base Builders  

---

## 📝 LinkedIn Post Copy

Enterprise knowledge doesn't live in one file format. It's scattered across PDFs, Word specs (`.docx`), Excel sheets (`.xlsx`), and slide decks (`.pptx`). 📄

Instead of wiring up four different Python parsers with brittle dependencies, PaperPilot gives you one local Rust engine that normalizes everything into clean, LLM-ready Markdown—and plugs straight into LangChain.

Same engine, your choice of interface:

🔗 **LangChain (`PaperPilotLoader`)**
```python
from recipes.langchain.paperpilot_loader import PaperPilotLoader

loader = PaperPilotLoader(
    file_path="quarterly_report.pdf",
    api_base="http://127.0.0.1:7823"
)
docs = loader.load()  # Semantically chunked LangChain Documents
```

💻 **CLI (PDF & Office to Markdown)**
```bash
paperpilot pdf-to-markdown --input quarterly_report.pdf --output report.md
paperpilot office to-markdown --input architecture.docx --output architecture.md
```

🌐 **REST API (Local Gateway)**
```python
import requests
resp = requests.post("http://localhost:7823/api/v1/pdf/office-to-markdown", json={
    "input": "architecture.docx",
    "output": "architecture.md"
})
```

One binary, zero cloud dependencies, consistent Markdown across every format.

⭐ GitHub: https://github.com/KrushnaVardhanReddy/PaperPilot

⚡ **Try it now:**
- `pip install paperpilot`
- `npx -y @usepaperpilot/mcp`

#LangChain #AI #RAG #Markdown #Rust #Python #OpenSource #PaperPilot
