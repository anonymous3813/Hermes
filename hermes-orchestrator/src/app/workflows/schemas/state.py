from operator import ior
from typing import Annotated, Any

from pydantic import BaseModel, Field

from app.workflows.schemas.plan import StateReference


class WorkflowState(BaseModel):
    """Name of node to input name to corresponding data"""
    artifacts: Annotated[dict[str, dict[str, Any]], ior] = Field(default_factory=dict)
    
    def add_artifact(self, artifact_ref: StateReference, artifact_data: Any) -> None:
        """Add an artifact to the workflow state."""
        if artifact_ref.node_id not in self.artifacts:
            self.artifacts[artifact_ref.node_id] = {}
        self.artifacts[artifact_ref.node_id][artifact_ref.data_name] = artifact_data
    
    def get_artifact(self, artifact_ref: StateReference) -> Any:
        """Retrieve an artifact by node ID and data name."""
        return self.artifacts.get(artifact_ref.node_id, {}).get(artifact_ref.data_name)