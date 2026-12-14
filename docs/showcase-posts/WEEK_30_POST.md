# Week 30: Vectorless Tree-Traversal RAG in 0.68ms (`to_tree`)

**Theme:** Zero-Embedding Agentic RAG  
**Tools Featured:** `paperpilot.to_tree`, `paperpilot.to_tree_bytes`, `pdf_bookmarks` (Python SDK & CLI)  
**Target Audience:** AI Engineers, RAG Architects, Agent Builders  

---

## 📝 LinkedIn Post Copy

You don't always need a vector database or embedding model to do RAG. 🌳

For structured documents—contracts, technical manuals, SEC filings—chunking into flat 500-token vectors destroys the document's hierarchy. An agent loses track of which section, clause, or appendix a paragraph belongs to.

PaperPilot's `to_tree` extracts a hierarchical JSON navigation tree directly from PDF outlines (`/Outlines`) or heading heuristics in **0.68 ms**—zero embeddings, zero vector DB, zero API calls.

Same engine, your choice of interface:

🐍 **Python SDK (Native Rust/PyO3 — 0.68ms)**
```python
import json
import paperpilot

# Extract hierarchical document tree from file or in-memory bytes
tree_json = paperpilot.to_tree("architecture_spec.pdf")
tree = json.loads(tree_json)

print(tree["source_type"])  # "pdf_outlines" or "heading_heuristics"
print(tree["total_pages"], len(tree["nodes"]))
```

💻 **CLI (Outline & Bookmark Inspection)**
```bash
paperpilot bookmarks --input architecture_spec.pdf --output bookmarks.json
```

🌐 **REST API (Local Gateway)**
```python
import requests
resp = requests.post("http://localhost:7823/api/v1/pdf/tools/pdf_bookmarks", json={
    "input": "architecture_spec.pdf",
    "output": "bookmarks.json"
})
```

Let your LLM traverse the table of contents like a human engineer—then fetch only the exact pages it needs.

⭐ GitHub: https://github.com/KrushnaVardhanReddy/PaperPilot

⚡ **Try it now:**
- `pip install paperpilot`
- `npx -y @usepaperpilot/mcp`

#AI #RAG #LLM #Rust #Python #OpenSource #PaperPilot
