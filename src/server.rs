use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler, ServiceExt, model::*,
    service::RequestContext, transport::stdio,
};

pub struct MyServer;

impl ServerHandler for MyServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
    }

    async fn list_tools(
        &self,
        request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        let tool = Tool {
            name: "get_schema",
            title: todo!(),
            description: todo!(),
            input_schema: todo!(),
            output_schema: todo!(),
            annotations: todo!(),
            execution: todo!(),
            icons: todo!(),
            meta: todo!(),
        };
        Ok(vec![tool])
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        let tool = Tool {
            name: "get_schema",
            title: todo!(),
            description: todo!(),
            input_schema: todo!(),
            output_schema: todo!(),
            annotations: todo!(),
            execution: todo!(),
            icons: todo!(),
            meta: todo!(),
        };
        Some(vec![tool])
    }
}
