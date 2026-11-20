from pathlib import Path
from typing import Any

from jinja2 import Environment, FileSystemLoader
from langchain.messages import AIMessage
from langchain_core.language_models import BaseChatModel


class Agent:
    def __init__(self, model: BaseChatModel, prompts_dir: Path):
        self._model = model
        self._prompt_env = Environment(
            loader=FileSystemLoader(prompts_dir),
            trim_blocks=True,
            lstrip_blocks=True,
        )
        self._system_prompt = self._prompt_env.get_template("system.md").render()

    def render(self, template_name: str, **context: Any) -> str:
        return self._prompt_env.get_template(template_name).render(**context)

    async def invoke(self, request: str) -> AIMessage: ...
