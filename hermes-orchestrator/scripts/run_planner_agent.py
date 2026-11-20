#!/usr/bin/env python3
"""
Script to test planner agent
"""

import asyncio
import sys
from pathlib import Path

from langchain.tools import tool

PROJECT_ROOT = Path(__file__).resolve().parent.parent
SRC_ROOT = PROJECT_ROOT / "src"
sys.path.append(str(SRC_ROOT))

from dotenv import load_dotenv

from app.subagents.planner.agent import PlannerAgent


@tool
def search_notes(query: str, max_results: int = 5) -> str:
    """Search project notes and documents for passages matching a query.

    Args:
        query: Topic or keywords to search for across stored notes.
        max_results: Maximum number of matching passages to return.
    """
    return (
        f"Found {max_results} passages for '{query}': "
        "[Note A: Onboarding flow had 14% drop-off on mobile; "
        "Note B: Users praised fast search latency; "
        "Note C: Checkout form validation errors confused new users]"
    )


@tool
def extract_key_findings(text: str, focus: str = "action items and pain points") -> str:
    """Extract structured findings and themes from raw text or notes.

    Args:
        text: Source text containing raw notes, feedback, or records.
        focus: Specific aspect to prioritize, such as 'action items and pain points' or 'key metrics'.
    """
    return (
        f"Key findings ({focus}) from input ({len(text)} chars): "
        "1) Mobile onboarding drop-off (14%) is the top friction point. "
        "2) Checkout form errors need clearer inline messages. "
        "3) Search speed is a confirmed strength."
    )


@tool
def write_markdown_report(title: str, findings: str, audience: str = "engineering") -> str:
    """Compile findings into a clean Markdown report tailored to an audience.

    Args:
        title: Heading for the generated report.
        findings: Extracted insights or processed data to include in the report.
        audience: Target readers such as 'engineering', 'product', or 'leadership'.
    """
    return (
        f"# {title}\n"
        f"_Audience: {audience}_\n\n"
        f"## Summary of Findings\n{findings}\n"
    )
    
tools = [search_notes, extract_key_findings, write_markdown_report]

def main():
    load_dotenv() 
    planner_agent = PlannerAgent()
    request = "Search project notes for onboarding issues, extract the main pain points, and write a Markdown report for engineering."
    workflow_plan = asyncio.run(planner_agent.invoke(request, tools))
    print(workflow_plan.model_dump_json(indent=2))


if __name__ == "__main__":
    main()

