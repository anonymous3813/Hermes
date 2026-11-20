from langchain.agents.middleware import AgentMiddleware

class LoggingMiddleware(AgentMiddleware):

    def __init__(self):
        super().__init__()

    def wrap_tool_call(self, request, handler):
        tool_call = request.tool_call

        print(f"Calling tool: {tool_call['name']}, Arguments: {tool_call['args']}", end=", ")

        try:
            result = handler(request)
            print(f"Result: {result}")
            return result
        except Exception as e:
            print(f"Tool failed: {e}")
            raise
        
    def wrap_model_call(self, request, handler):
        print("Calling model, ", end="")

        try:
            result = handler(request)
            print(f"Model response: {result}")
            return result
        except Exception as e:
            print(f"Model call failed: {e}")
            raise