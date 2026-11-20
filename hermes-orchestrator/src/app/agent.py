from dotenv import load_dotenv
from langchain.agents import create_agent
from langchain.tools import tool
from langchain_core.runnables import RunnableConfig
from uuid_utils import uuid7

from src.app.middleware import LoggingMiddleware
from src.app.tools import tools

load_dotenv()

from langchain.chat_models import init_chat_model

model = init_chat_model(
    "gemini-3.5-flash-lite",
    model_provider="google-genai",
    temperature=0.5,
    timeout=600,
    max_tokens=25000,
    streaming=True,
)

agent = create_agent(model=model, tools=tools, middleware=[
    LoggingMiddleware()
])


config: RunnableConfig = {"configurable": {"thread_id": str(uuid7())}}

result = agent.invoke(
    {"messages": [{"role": "user", "content": "What is my dog's favorite color?"}]},
    config=config,
)

print(result["messages"][-1]["text"])
