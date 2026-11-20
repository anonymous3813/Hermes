from enum import Enum

from langchain.chat_models import init_chat_model

# from langchain_core.output_parsers import StrOutputParser
# model = init_chat_model("qwen2.5:1.5b", model_provider="ollama")
# chain = model | StrOutputParser()

class ModelRole(Enum):
    GENERAL = "general"
    PLANNER = "planner"
    ROUTER = "router"


MODEL_CONFIGS = {
    ModelRole.GENERAL: {
        "model": "gemini-2.5-flash",
        "model_provider": "google_genai",
        "temperature": 0.3,
    },

    ModelRole.PLANNER: {
        "model": "gemini-3.5-flash-lite",
        "model_provider": "google_genai",
        "temperature": 0.1,
    },

    ModelRole.ROUTER: {
        "model": "gemini-2.5-flash",
        "model_provider": "google_genai",
        "temperature": 0.0,
    },
}


def get_model(role: ModelRole):
    config = MODEL_CONFIGS[role]
    return init_chat_model(**config)