# Case Study: Analyzing a Plain Prompt

This case study demonstrates how PromptDbg can analyze any prompt—**without annotations**—and automatically discover rules, detect issues, and suggest debugging breakpoints.

## The Prompt

Here's a simple customer service prompt with no special syntax, just plain natural language:

```text
You are a helpful customer service agent for an online store.

Be friendly but professional. Never share customer personal data.

If the customer asks for a refund, check if it's within 30 days of purchase.
For orders over $500, escalate to a manager.

Customer: {{ customer.name }}
Order: #{{ order.id }} - ${{ order.total }}
Issue: {{ issue }}

Please help resolve their issue.
```

No `// @rule` annotations. No `// @breakpoint` markers. Just a prompt.

## Step 1: Analyze the Prompt

Run PromptDbg's analyze command:

```bash
$ promptdbg analyze plain-prompt.txt
```

**Output:**

```
=== IR Nodes (5) ===
  [Rule] RULE:HELPFUL_CUSTOMER_SERVICE_AGENT - Be friendly but professional.
  [Rule] RULE:NEVER_SHARE_PERSONAL_DATA - Never share customer personal data.
  [Rule] RULE:CHECK_REFUND_WITHIN_30_DAYS - Check if refund request is within 30 days of purchase.
  [Rule] RULE:ESCALATE_ORDERS_OVER_500 - Escalate orders over $500 to a manager.
  [Rule] RULE:RESOLVE_CUSTOMER_ISSUE - Help resolve the customer's issue.

=== Diagnostics (3) ===
  [Warning] Line 4: Missing edge case handling for refund requests outside the 30-day window.
  [Warning] Line 5: No instructions on how to handle orders that are exactly $500.
  [Warning] Line 4: The rule for checking refunds does not specify what to do if the request is outside the 30-day window.
```

### What PromptDbg Discovered

**5 Implicit Rules** extracted from plain English:

| Rule | Source Text |
|------|-------------|
| `RULE:HELPFUL_CUSTOMER_SERVICE_AGENT` | "Be friendly but professional" |
| `RULE:NEVER_SHARE_PERSONAL_DATA` | "Never share customer personal data" |
| `RULE:CHECK_REFUND_WITHIN_30_DAYS` | "check if it's within 30 days of purchase" |
| `RULE:ESCALATE_ORDERS_OVER_500` | "For orders over $500, escalate to a manager" |
| `RULE:RESOLVE_CUSTOMER_ISSUE` | "Please help resolve their issue" |

**3 Potential Issues** detected:

1. **Missing edge case**: What happens if a refund is requested *outside* the 30-day window? The prompt doesn't say.
2. **Boundary ambiguity**: Orders "over $500" escalate—but what about exactly $500?
3. **Incomplete instruction**: The refund rule says to "check" the 30-day policy but doesn't specify the action if it fails.

## Step 2: Get Breakpoint Suggestions

Ask PromptDbg where to add debugging breakpoints:

```bash
$ promptdbg breakpoints plain-prompt.txt
```

**Output:**

```
=== Suggested Breakpoints (5) ===

[████░] RULE:NEVER_SHARE_PERSONAL_DATA (95%)
  This is a critical safety check to ensure customer privacy is maintained.

[████░] RULE:CHECK_REFUND_WITHIN_30_DAYS (90%)
  This is where complex decision logic occurs regarding refund eligibility.

[████░] RULE:ESCALATE_ORDERS_OVER_500 (85%)
  This handles an edge case for high-value orders that require special handling.

[████░] RULE:HELPFUL_CUSTOMER_SERVICE_AGENT (80%)
  This is where the output format changes to ensure a friendly tone is maintained.

[███░░] RULE:RESOLVE_CUSTOMER_ISSUE (75%)
  This is where user input is first processed to address the customer's specific issue.
```

### Breakpoint Confidence Scores

PromptDbg ranks breakpoints by importance:

- **95% - Privacy rule**: Highest priority because data leaks are critical failures
- **90% - Refund logic**: Complex decision with edge cases
- **85% - Escalation rule**: Business logic that affects workflow
- **80% - Tone rule**: Output quality check
- **75% - Issue resolution**: General processing checkpoint

## Step 3: Run the Prompt

Execute with sample context:

```bash
$ promptdbg run plain-prompt.txt --context '{
  "customer": {"name": "Alice"},
  "order": {"id": "12345", "total": 299},
  "issue": "I want a refund, the item arrived damaged"
}'
```

**Output:**

```
Hello Alice,

Thank you for reaching out regarding your order #12345. I'm sorry to hear
that your item arrived damaged.

I can see your order was for $299. I'd be happy to help process a refund
for you. Since this is a quality issue, I'll initiate the refund right away.

You should see the credit back to your original payment method within
3-5 business days.

Is there anything else I can help you with?

Best regards,
Customer Service
```

## Key Takeaways

1. **Annotations are optional** - PromptDbg analyzes any prompt, discovering structure from natural language.

2. **Automatic rule extraction** - The LLM identifies implicit rules, conditions, and constraints without explicit markup.

3. **Proactive issue detection** - Edge cases and ambiguities are flagged before they cause production failures.

4. **Smart breakpoint suggestions** - Debugging points are ranked by criticality, helping you focus on what matters.

5. **Works with templates** - Variable syntax like `{{ customer.name }}` is recognized and tracked.

## When to Add Annotations

While annotations are optional, they're useful when you want to:

- **Explicitly name rules** for clearer debugging output
- **Override LLM interpretation** if it misidentifies something
- **Set exact breakpoint locations** for step-through debugging
- **Document intent** for team collaboration

Example with annotations:

```text
// @rule RULE:PRIVACY
// Never share customer personal data including email, phone, or address.

// @rule RULE:REFUND_POLICY
// Refunds are allowed within 30 days. After 30 days, offer store credit only.

// @breakpoint BP:ESCALATION_CHECK
For orders over $500, escalate to a manager.
```

But as this case study shows, you can get significant value from PromptDbg on any existing prompt—no changes required.
