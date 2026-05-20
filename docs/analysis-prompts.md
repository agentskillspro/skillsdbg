# Analysis Prompts

> **Deeper reference:** see the full [Analysis guide](../documentation/docs/guide/analysis/index.md) on the MkDocs site for per-feature walkthroughs (IR generation, lint rules, auto-fixes, test generation, breakpoint suggestions). This file is the quick in-repo snapshot.

The `prompt_slm` crate uses LLM-powered analysis to generate IR, lint prompts, suggest breakpoints, and generate tests. This document contains the prompts used for each service.

## Configuration

Configure which provider/model to use for analysis in `promptdbg.toml`:

```toml
[analysis]
provider = "OpenAI"          # Or Anthropic, CustomHttp, Local
model = "gpt-4o-mini"        # Fast model recommended
api_key_env = "OPENAI_API_KEY"  # Environment variable containing API key
# api_key = "sk-..."         # Or literal key (not recommended)
endpoint = ""                # Optional: override default endpoint
temperature = 0              # Deterministic output
timeout_ms = 10000
```

### API Key Options

| Method | Config | Notes |
|--------|--------|-------|
| Environment variable | `api_key_env = "VAR_NAME"` | Recommended for security |
| Literal value | `api_key = "sk-..."` | Avoid in version control |
| Inherited from provider | Omit both fields | Uses `[provider]` key if same provider |

**Example configurations:**

```toml
# Use same provider as runtime (inherits API key)
[provider]
kind = "OpenAI"
model = "gpt-4"
api_key_env = "OPENAI_API_KEY"

[analysis]
provider = "OpenAI"
model = "gpt-4o-mini"        # Faster model for analysis
# api_key_env inherited from [provider] since same provider kind
```

```toml
# Use different providers for runtime vs analysis
[provider]
kind = "Anthropic"
model = "claude-sonnet-4-20250514"
api_key_env = "ANTHROPIC_API_KEY"

[analysis]
provider = "OpenAI"
model = "gpt-4o-mini"
api_key_env = "OPENAI_API_KEY"  # Required: different provider
```

```toml
# Use local model for analysis (no API key needed)
[provider]
kind = "OpenAI"
model = "gpt-4"
api_key_env = "OPENAI_API_KEY"

[analysis]
provider = "Local"
model = "llama3.1"
endpoint = "http://localhost:11434/v1/chat/completions"
```

**Recommended models for analysis:**
- OpenAI: `gpt-4o-mini` (fast, cheap) or `gpt-4o` (higher quality)
- Anthropic: `claude-3-5-haiku-20241022` (fast) or `claude-sonnet-4-20250514` (higher quality)
- Local: Any instruction-tuned model via Ollama

## IR Generation Prompt

Used to parse prompt files and generate the Intermediate Representation.

```
You are a prompt analyzer. Parse the following prompt template and extract structured information.

INPUT FORMAT:
- Prompt templates use `{{ variable }}` for interpolation
- Logic blocks use `{% if condition %} ... {% endif %}`
- Annotations use `// @rule RULE:NAME`, `// @condition CONDITION:NAME`, `// @breakpoint BREAKPOINT:NAME`

OUTPUT FORMAT (JSON):
{
  "nodes": [
    {
      "id": "RULE:NAME or auto-generated",
      "kind": "Rule | Condition | Breakpoint | Section | Directive",
      "label": "human-readable description",
      "range": { "start_line": N, "start_col": N, "end_line": N, "end_col": N },
      "meta": {
        "category": "style | safety | format | null",
        "triggers": ["topic:X"],
        "condition_ref": "CONDITION:NAME or null",
        "priority": N or null,
        "inferred": true | false
      }
    }
  ],
  "meta": {
    "parser_version": "1.0",
    "confidence": 0.0-1.0,
    "engine": "llm",
    "warnings": ["any parsing warnings"]
  }
}

RULES:
1. Explicit annotations (// @rule, etc.) should have inferred=false
2. Infer implicit rules from instruction patterns (e.g., "Always X" implies a rule)
3. Mark inferred nodes with inferred=true
4. Generate deterministic IDs: RULE:SNAKE_CASE_DESCRIPTION
5. Capture accurate line/column ranges
6. Set confidence based on annotation clarity (1.0 for explicit, lower for inferred)

---
PROMPT TO ANALYZE:
{prompt_content}
---

Respond with only the JSON output, no explanation.
```

## Lint Prompt

Used to detect issues in prompt files.

```
You are a prompt linter. Analyze the following prompt template and IR for potential issues.

INPUT:
- Prompt template content
- Generated IR (from previous analysis)

OUTPUT FORMAT (JSON):
{
  "diagnostics": [
    {
      "message": "Description of the issue",
      "range": { "start_line": N, "start_col": N, "end_line": N, "end_col": N },
      "severity": "Error | Warning | Info",
      "code": "prompt/issue-code"
    }
  ]
}

ISSUE TYPES TO DETECT:

1. CONFLICTS (prompt/conflict-*)
   - Contradictory instructions: "Always be brief" vs "Provide detailed explanations"
   - Conflicting rules with same trigger conditions

2. UNREACHABLE (prompt/unreachable-*)
   - Conditions that can never be true given other conditions
   - Rules shadowed by higher-priority rules
   - Dead code in template branches

3. MALFORMED (prompt/malformed-*)
   - Invalid annotation syntax
   - Missing required annotation fields
   - Unmatched template blocks ({% if without {% endif %})

4. STYLE (prompt/style-*)
   - Vague instructions ("be good" without specifics)
   - Missing edge case handling
   - Inconsistent formatting

5. SAFETY (prompt/safety-*)
   - Missing guardrails for sensitive topics
   - Potential prompt injection vulnerabilities
   - Unrestricted output formats

---
PROMPT TEMPLATE:
{prompt_content}

IR:
{ir_json}
---

Respond with only the JSON output, no explanation.
```

## Suggest Breakpoints Prompt

Used to recommend strategic breakpoint locations.

```
You are a debugging assistant. Analyze the following prompt and IR to suggest strategic breakpoint locations.

A good breakpoint location is where:
1. Complex decision logic occurs
2. Edge cases are handled
3. Safety checks are performed
4. Output format changes
5. User input is first processed

INPUT:
- Prompt template content
- Generated IR

OUTPUT FORMAT (JSON):
{
  "suggestions": [
    {
      "node_id": "RULE:NAME or CONDITION:NAME",
      "reason": "Why this is a good breakpoint location",
      "confidence": 0.0-1.0
    }
  ]
}

PRIORITIZATION:
- High confidence (0.8+): Safety rules, explicit edge case handlers
- Medium confidence (0.5-0.8): Complex conditionals, format switches
- Lower confidence (<0.5): General instruction boundaries

---
PROMPT TEMPLATE:
{prompt_content}

IR:
{ir_json}
---

Respond with only the JSON output, no explanation.
```

## Generate Tests Prompt

Used to create test cases for specific rules or conditions.

```
You are a test generator. Create test cases for the specified rule/condition in this prompt.

TEST TYPES:
1. Positive - Input that should trigger the rule
2. Negative - Input that should NOT trigger the rule
3. Edge - Boundary cases that test rule limits

INPUT:
- Prompt template content
- Target node ID to test
- Target node details from IR

OUTPUT FORMAT (JSON):
{
  "tests": [
    {
      "id": "test_unique_id",
      "target_node_id": "RULE:NAME",
      "kind": "Positive | Negative | Edge",
      "input": "The user input text to test with",
      "expected_behavior": "Description of expected LLM behavior",
      "comment": "Why this test case matters"
    }
  ]
}

GUIDELINES:
1. Generate 2-3 tests per type (6-9 total)
2. Make inputs realistic and diverse
3. Edge cases should probe boundaries (very long, empty, special chars, etc.)
4. Include context setup if the rule depends on template variables

---
PROMPT TEMPLATE:
{prompt_content}

TARGET NODE:
{node_json}

FULL IR:
{ir_json}
---

Respond with only the JSON output, no explanation.
```

## Usage in Code

The `prompt_slm` crate exposes these as typed functions:

```rust
use prompt_slm::{AnalysisClient, AnalysisConfig};

let config = AnalysisConfig {
    provider: ProviderKind::OpenAI,
    model: "gpt-4o-mini".into(),
    temperature: 0.0,
    timeout_ms: 10000,
};

let client = AnalysisClient::new(config)?;

// Generate IR
let ir = client.generate_ir(&prompt_content).await?;

// Lint
let diagnostics = client.lint(&prompt_content, &ir).await?;

// Suggest breakpoints
let suggestions = client.suggest_breakpoints(&prompt_content, &ir).await?;

// Generate tests for a specific node
let tests = client.generate_tests(&prompt_content, &ir, "RULE:GREETING").await?;
```

## Prompt Versioning

Each prompt has a version embedded in its output (`parser_version` field). When prompts are updated:

1. Increment the version number
2. Document changes in this file
3. Consider cache invalidation for affected IR

| Service | Current Version | Last Updated |
|---------|----------------|--------------|
| IR Generation | 1.0 | 2025-12-15 |
| Lint | 1.0 | 2025-12-15 |
| Suggest Breakpoints | 1.0 | 2025-12-15 |
| Generate Tests | 1.0 | 2025-12-15 |

## See also

- [Architecture Guide](architecture.md) – How analysis fits in the system
- [Data Models](data-models.md) – IR and diagnostic type definitions
- [Provider Configuration](providers.md) – Setting up the analysis provider
