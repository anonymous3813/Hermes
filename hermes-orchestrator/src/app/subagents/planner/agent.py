from pathlib import Path
from typing import cast

from langchain.tools import BaseTool

from app.models import ModelRole, get_model
from app.subagents.base import Agent
from app.workflows.schemas.plan import WorkflowPlan

PROMPT_DIR = Path(__file__).parent / "prompts"


class PlannerAgent(Agent):
    def __init__(self):
        super().__init__(model=get_model(ModelRole.PLANNER), prompts_dir=PROMPT_DIR)

        self.structured_model = self._model.with_structured_output(
            WorkflowPlan, method="json_schema"
        )

    async def invoke(self, request: str, tools: list[BaseTool]) -> WorkflowPlan:
        request_prompt = self._prompt_env.get_template("request.md").render(request = request, tools=tools)
        print(f"Request Prompt:\n{request_prompt}\n{'-'*40}")
        result = await self.structured_model.ainvoke(
            [("system", self._system_prompt), ("human", request_prompt)]
        )

        return cast(WorkflowPlan, result)
