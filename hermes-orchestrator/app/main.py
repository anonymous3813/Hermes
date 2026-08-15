from langchain_core.tools import tool
from langchain.chat_models import init_chat_model
from langchain_core.output_parsers import StrOutputParser
from dotenv import load_dotenv
from langchain_core.messages.utils import convert_to_messages
from langgraph.graph import add_messages
from langgraph.graph.message import Messages
from langchain.messages import (
    SystemMessage,
    HumanMessage,
    ToolCall,
)
from langchain_core.messages import BaseMessage
from langgraph.func import entrypoint, task

load_dotenv()

model = init_chat_model("google_genai:gemini-3.5-flash-lite")
chain = model | StrOutputParser()
print("hello world")


@tool
def add(a: int, b: int) -> int:
    """Adds `a` and `b`.

    Args:
        a: First int
        b: Second int
    """
    return a + b


@tool
def divide(a: int, b: int) -> float:
    """Divide `a` and `b`.

    Args:
        a: First int
        b: Second int
    """
    return a / b


@tool
def multiply(a: int, b: int) -> int:
    """Multiply `a` and `b`.

    Args:
        a: First int
        b: Second int
    """
    return a * b

@tool
def get_favorite_color() -> str:
    """Retreive my dog's favorite color

    Args:
        none 
    """
    return "blue"


tools = [add, divide, multiply, get_favorite_color]
tools_by_name = {tool.name: tool for tool in tools}
model_with_tools = model.bind_tools(tools)


@task
def call_llm(messages: Messages):
    system_msg = SystemMessage(
        content="You are a helpful assistant tasked with performing arithmetic on a set of inputs"
    )
    
    return model_with_tools.invoke([system_msg, *messages])


@task
def call_tool(tool_call: ToolCall):
    tool = tools_by_name[tool_call["name"]]
    return tool.invoke(tool_call)


@entrypoint()
def agent(messages: Messages):
    model_response = call_llm(messages).result()

    while True:
        if not model_response.tool_calls:
            break

        tool_result_futures = [
            call_tool(tool_call) for tool_call in model_response.tool_calls
        ]
        tool_results = [
            tool_result_future.result() for tool_result_future in tool_result_futures
        ]
        messages = add_messages(messages, [model_response, *tool_results])
        model_response = call_llm(messages).result()

    messages = add_messages(messages, model_response)
    return messages


messages = [HumanMessage(content="What is my dog's favorite color?")]
stream = agent.stream_events(messages, version="v3")
for snapshot in stream.values:
    print(snapshot)
    print("\n")

