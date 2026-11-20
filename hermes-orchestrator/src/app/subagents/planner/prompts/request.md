## User Request
{{ request }}

## Available Tools
{% if tools %}
Select tools strictly from the list below when creating `"tool"` nodes:
{% for tool in tools %}
- **{{ tool.name }}**: {{ tool.description }}
  {% for name, info in tool.args.items() %}
  - `{{ name }}` ({{ info.type }}): {{ info.description }}
  {% endfor %}
{% endfor %}
{% else %}
No external tools are available. Prefer `"model"` or `"transform"` nodes.
{% endif %}