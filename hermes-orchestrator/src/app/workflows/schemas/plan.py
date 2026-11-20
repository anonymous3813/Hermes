from enum import Enum
from typing import Any, ClassVar, Literal

from pydantic import BaseModel, Field, computed_field


class ConditionOperator(str, Enum):
    EQUALS = "equals"
    NOT_EQUALS = "not_equals"
    GREATER_THAN = "greater_than"
    LESS_THAN = "less_than"
    GREATER_EQUAL = "greater_equal"
    LESS_EQUAL = "less_equal"
    CONTAINS = "contains"
    NOT_CONTAINS = "not_contains"
    EXISTS = "exists"
    IS_TRUE = "is_true"
    IS_FALSE = "is_false"


class Condition(BaseModel):
    field: str
    operator: ConditionOperator
    value: Any | None = None


class Ref(BaseModel):
    node: str
    field: str | None = None


class Node(BaseModel):
    id: str
    inputs: dict[str, Ref]
    outputs: dict[str, Any] = Field(default_factory=dict)

class ToolNode(Node):
    node_type: ClassVar[Literal["tool"]] = "tool"
    tool_name: str

    @computed_field
    @property
    def type(self) -> Literal["tool"]:
        return self.node_type


class ModelNode(Node):
    node_type: ClassVar[Literal["model"]] = "model"
    model_name: str

    @computed_field
    @property
    def type(self) -> Literal["model"]:
        return self.node_type


class TransformNode(Node):
    node_type: ClassVar[Literal["transform"]] = "transform"
    code: str

    @computed_field
    @property
    def type(self) -> Literal["transform"]:
        return self.node_type


NodeType = ToolNode | ModelNode | TransformNode


class BaseEdge(BaseModel):
    source_id: str


class Edge(BaseEdge):
    target_id: str


class ConditionalEdge(BaseEdge):
    targets: dict[str, Condition]


class DecisionEdge(BaseEdge):
    targets: dict[str, str]
    decision: str


class WorkflowPlan(BaseModel):
    nodes: list[NodeType]
    # edges: list[Edge]
