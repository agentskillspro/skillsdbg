---
icon: material/lifebuoy
---

# Troubleshooting

Solutions for common issues you may encounter when using PromptDbg. Each section includes symptoms, causes, and step-by-step fixes.

---

## Daemon Not Starting

!!! failure "Symptom"

    VS Code reports "PromptDbg: Failed to start language server" or the CLI hangs on startup.

### Possible Causes and Fixes

=== "Binary not found"

    The `promptdbg` binary is not on your PATH.

    ```bash title="Verify the binary is accessible"
    which promptdbg
    ```

    If this returns nothing, add the binary to your PATH:

    ```bash
    export PATH="$PATH:/path/to/promptdbg/target/release"
    ```

    Then restart VS Code or your terminal session.

=== "Port conflict"

    Another process is using the port the LSP/DAP server needs.

    ```bash title="Check for port conflicts"
    lsof -i :9257  # default LSP port
    ```

    Kill the conflicting process or configure a different port:

    ```toml title="promptdbg.toml"
    [lsp]
    port = 9258
    ```

=== "Permission denied"

    The binary lacks execute permissions.

    ```bash title="Fix permissions"
    chmod +x /path/to/promptdbg/target/release/promptdbg
    ```

=== "Stale lock file"

    A previous crash left a lock file behind.

    ```bash title="Remove stale lock"
    rm -f ~/.cache/promptdbg/daemon.lock
    ```

    Then retry starting the daemon.

---

## Provider Authentication Errors

!!! failure "Symptom"

    ```text
    [ERROR] Provider authentication failed: 401 Unauthorized
    ```

    Or: `API key not found for provider "openai"`

### Possible Causes and Fixes

=== "Missing API key"

    The environment variable is not set in your current shell.

    ```bash title="Verify the key is set"
    echo $OPENAI_API_KEY    # Should not be empty
    echo $ANTHROPIC_API_KEY
    ```

    !!! warning "VS Code terminal vs system shell"

        Environment variables set in your system shell may not be available in the VS Code integrated terminal. Add them to your shell profile (`~/.bashrc`, `~/.zshrc`) and restart VS Code, or set them in your VS Code `settings.json`:

        ```json title=".vscode/settings.json"
        {
          "terminal.integrated.env.linux": {
            "OPENAI_API_KEY": "sk-..."
          }
        }
        ```

=== "Invalid API key"

    The key is set but incorrect, expired, or revoked.

    ```bash title="Test the key directly"
    curl -H "Authorization: Bearer $OPENAI_API_KEY" \
      https://api.openai.com/v1/models
    ```

    If this returns a 401, generate a new key from your provider's dashboard.

=== "Wrong provider configured"

    The config file specifies one provider but you have credentials for another.

    ```bash title="Check resolved config"
    promptdbg config show
    ```

    Verify the `provider.name` matches the API key you have set.

=== "Key in wrong env var"

    The `api_key_env` field in your config points to a non-existent variable.

    ```toml title="Verify api_key_env in promptdbg.toml"
    [provider]
    name = "openai"
    api_key_env = "OPENAI_API_KEY"  # Must match your actual env var name
    ```

---

## Template Parse Errors

!!! failure "Symptom"

    ```text
    [ERROR] Template parse error at line 5: unexpected tag "{% endfor %}"
    ```

    Or: `Unclosed block tag` / `Unknown variable`

### Possible Causes and Fixes

=== "Mismatched block tags"

    Every `{% if %}` needs `{% endif %}`, every `{% for %}` needs `{% endfor %}`.

    ```text title="Incorrect"
    {% if user_name %}
    Hello, {{ user_name }}!
    {% endfor %}  <!-- Wrong closing tag -->
    ```

    ```text title="Correct"
    {% if user_name %}
    Hello, {{ user_name }}!
    {% endif %}
    ```

=== "Unclosed variable braces"

    Variable interpolation requires matching double braces.

    ```text title="Incorrect"
    Hello, {{ user_name }!  <!-- Missing closing brace -->
    ```

    ```text title="Correct"
    Hello, {{ user_name }}!
    ```

=== "Invalid annotation syntax"

    Annotations must follow the exact format `// @keyword`.

    ```text title="Incorrect"
    //@rule RULE:NAME       <!-- Missing space after // -->
    # @rule RULE:NAME       <!-- Wrong comment style -->
    // @ rule RULE:NAME     <!-- Space between @ and keyword -->
    ```

    ```text title="Correct"
    // @rule RULE:NAME
    ```

=== "Encoding issues"

    The template file must be UTF-8 encoded.

    ```bash title="Check file encoding"
    file hello.prompt.rtpl
    ```

    If it reports something other than UTF-8 or ASCII, convert it:

    ```bash
    iconv -f ISO-8859-1 -t UTF-8 hello.prompt.rtpl > hello-fixed.prompt.rtpl
    ```

---

## No IR Generated

!!! failure "Symptom"

    ```text
    [WARN] Analysis produced empty IR for template
    ```

    Or: The analysis command returns no output and no errors.

### Possible Causes and Fixes

=== "No annotations present"

    IR generation requires at least one `@rule` or `@condition` annotation.

    ```text title="Add annotations to your template"
    // @rule RULE:MAIN
    Your prompt content here...
    ```

=== "Analysis provider not configured"

    The analysis engine needs its own provider configuration.

    ```bash title="Check analysis config"
    promptdbg config show | grep -A3 "Analysis"
    ```

    Ensure the `[analysis]` section exists and `enabled = true`:

    ```toml title="promptdbg.toml"
    [analysis]
    enabled = true
    provider = "openai"
    model = "gpt-4"
    ```

=== "Analysis disabled"

    Analysis may be explicitly disabled in config or annotations.

    ```bash title="Check for disabling annotation"
    grep "@analysis.*enabled=false" hello.prompt.rtpl
    ```

    Remove or change the annotation:

    ```text
    // @analysis enabled=true
    ```

=== "Template too large"

    Very large templates may exceed the analysis model's context window.

    !!! tip "Split large templates"

        Break templates larger than 4000 tokens into smaller modules and use `{% include %}` directives.

---

## Timeout Errors

!!! failure "Symptom"

    ```text
    [ERROR] Request timed out after 30s
    ```

    Or: The CLI hangs and eventually reports a timeout.

### Possible Causes and Fixes

=== "Slow provider response"

    Increase the timeout for large or complex prompts:

    ```bash title="CLI override"
    promptdbg run prompt.rtpl --timeout 120
    ```

    ```toml title="Config file"
    [provider]
    timeout = 120
    ```

    ```text title="Per-file annotation"
    // @timeout 120
    ```

=== "Network issues"

    Test connectivity to your provider:

    ```bash title="Test OpenAI connectivity"
    curl -s -o /dev/null -w "%{http_code}" https://api.openai.com/v1/models \
      -H "Authorization: Bearer $OPENAI_API_KEY"
    ```

    If this times out, check your firewall, proxy, or VPN settings.

=== "Provider rate limiting"

    You may be hitting API rate limits. Check response headers:

    ```bash title="Check rate limit headers"
    curl -I https://api.openai.com/v1/chat/completions \
      -H "Authorization: Bearer $OPENAI_API_KEY" \
      -H "Content-Type: application/json" \
      -d '{"model": "gpt-4", "messages": [{"role": "user", "content": "test"}]}'
    ```

    !!! tip "Enable caching to reduce API calls"

        ```toml title="promptdbg.toml"
        [cache]
        enabled = true
        ttl = 3600
        ```

=== "Large context payload"

    Templates with very large context objects may take longer. Reduce context size or stream results:

    ```bash
    promptdbg run prompt.rtpl --context small-context.json --timeout 60
    ```

---

## Connection Refused (Local Providers)

!!! failure "Symptom"

    ```text
    [ERROR] Connection refused: http://localhost:11434
    ```

    Or: `Failed to connect to local provider`

### Possible Causes and Fixes

=== "Local server not running"

    Start your local model server before running PromptDbg:

    ```bash title="Start Ollama"
    ollama serve
    ```

    ```bash title="Verify it is running"
    curl http://localhost:11434/api/tags
    ```

=== "Wrong port"

    Verify the port matches your local server's configuration:

    ```toml title="promptdbg.toml"
    [provider]
    name = "local"
    base_url = "http://localhost:11434"  # Ollama default
    ```

    Common default ports:

    | Server | Default Port |
    |--------|-------------|
    | Ollama | 11434 |
    | LocalAI | 8080 |
    | llama.cpp server | 8080 |
    | vLLM | 8000 |

=== "Firewall blocking localhost"

    Some restrictive environments block localhost connections:

    ```bash title="Test local connectivity"
    curl -v http://localhost:11434/
    ```

    If blocked, check your firewall rules or try `127.0.0.1` instead of `localhost`.

=== "Model not downloaded"

    The local server is running but the specified model is not available:

    ```bash title="Pull the model (Ollama example)"
    ollama pull llama3
    ```

    ```bash title="Verify available models"
    ollama list
    ```

---

## Getting More Help

??? info "Enable debug logging"

    For any issue, enable verbose logging to get detailed diagnostics:

    ```bash
    PROMPTDBG_LOG_LEVEL=debug promptdbg run prompt.rtpl --verbose
    ```

    Or set it in your config:

    ```toml title="promptdbg.toml"
    [telemetry]
    enabled = true
    ```

??? info "Reset all state"

    If things are in a broken state, reset PromptDbg's local data:

    ```bash
    rm -rf .promptdbg/         # Project-level state
    rm -rf ~/.cache/promptdbg/ # User-level cache
    ```

    Then run `promptdbg config show` to verify a clean state.

??? info "Report a bug"

    If none of the above solutions work, please file an issue:

    ```bash
    # Gather diagnostic info
    promptdbg --version
    rustc --version
    uname -a

    # Include the debug log
    PROMPTDBG_LOG_LEVEL=debug promptdbg run prompt.rtpl --verbose 2> debug.log
    ```

    Open an issue at [github.com/skelf-research/lmdbg/issues](https://github.com/skelf-research/lmdbg/issues) with the debug log attached.

---

## Next Steps

- [Configuration](configuration.md) -- Review your configuration setup
- [Installation](installation.md) -- Reinstall if needed
- [VS Code Troubleshooting](../vscode/troubleshooting.md) -- Editor-specific issues
