
from langchain.tools import tool


@tool
def get_favorite_color() -> str:
    """Retreive my dog's favorite color

    Args:
        none 
    """
    return "blue"

@tool
def get_weather() -> str:
    """Retrieve the current weather

    Args:
        none
    """
    return "sunny"

tools = [get_favorite_color, get_weather]
