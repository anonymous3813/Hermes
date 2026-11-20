from typing import Any

from langchain_core.tools import BaseTool
from langgraph.graph import StateGraph

from app.workflows.schemas.plan import (
    StateReference,
    ToolNode,
    WorkflowPlan,
)
from app.workflows.schemas.state import WorkflowState
from app.workflows.tool_registry import ToolRegistry


class WorkflowExecutor:
    def __init__(self, tool_registry: ToolRegistry):
        self.tool_registry = tool_registry

    def compile(self, workflow: WorkflowPlan) -> StateGraph:
        graph = StateGraph(WorkflowState)

        for node in workflow.nodes:
            match node:
                case ToolNode():
                    tool = self.tool_registry.require(node.tool_name)

                    graph.add_node(
                        node.id,
                        build_tool_node(node, tool),
                    )

        return graph


def resolve_inputs(state: WorkflowState, inputs: list[StateReference]) -> dict:
    resolved_inputs = {}
    for input_ref in inputs:
        artifact = state.get_artifact(input_ref)
        if artifact is None:
            raise ValueError(
                f"Artifact for node '{input_ref.node_id}' and data '{input_ref.data_name}' not found in state."
            )
        resolved_inputs[input_ref.data_name] = artifact
    return resolved_inputs

def build_tool_node(node: ToolNode, tool: BaseTool):
    async def execute_tool(state: WorkflowState) -> dict[str, Any]:
        inputs = resolve_inputs(state, node.inputs)
        result = await tool.ainvoke(inputs)
        return {"artifacts": {node.id: result}}

    return execute_tool
