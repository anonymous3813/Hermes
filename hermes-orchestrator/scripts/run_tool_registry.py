#!/usr/bin/env python3
"""
Script to test workflow registry and its components.
"""

import sys
from pathlib import Path

PROJECT_ROOT = Path(__file__).resolve().parent.parent
SRC_ROOT = PROJECT_ROOT / "src"
sys.path.append(str(SRC_ROOT))


from pprint import pprint

from langchain_core.tools import tool

from app.workflows.tool_registry import ToolRegistry


@tool
def fetch_documents(query: str, limit: int = 5) -> str:
    """Retrieve relevant documents and excerpts for a search query.

    Args:
        query: Search terms describing the information needed.
        limit: Maximum number of matching documents to return.
    """
    return (
        f"Retrieved {limit} documents for '{query}': "
        "[Doc 1: Q3 rollout notes, Doc 2: latency benchmarks, Doc 3: customer feedback]"
    )


@tool
def analyze_sentiment(text: str) -> str:
    """Evaluate the overall tone and sentiment of a block of text.

    Args:
        text: Input passage to analyze for sentiment.
    """
    preview = text.strip().replace("\n", " ")[:60]
    return f"Sentiment: positive (0.78 confidence) for text starting with '{preview}'"


@tool
def format_summary(content: str, style: str = "bullet") -> str:
    """Format content into a structured summary for downstream consumption.

    Args:
        content: Source text or findings to organize into a summary.
        style: Output layout format, such as 'bullet' or 'executive'.
    """
    return f"[{style.upper()} SUMMARY]\n{content}"


@tool
def get_weather(city: str, units: str = "celsius") -> str:
    """Get the current weather for a city.

    Args:
        city: The name of the city to look up.
        units: Temperature scale, either 'celsius' or 'fahrenheit'.
    """
    return f"20 degrees {units} in {city}"

tools = [fetch_documents, analyze_sentiment, format_summary, get_weather]

def main():
    tool_registry = ToolRegistry()
    for t in tools:
        tool_registry.register(t)
    pprint(tool_registry.get_all())


if __name__ == "__main__":
    main()
