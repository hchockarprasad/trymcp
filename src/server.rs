use mongodb::bson::Document;
use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler, ServiceExt, model::*, object,
    service::RequestContext, transport::stdio,
};

pub struct MyServer {
    pub mongo: mongodb::Client,
}

impl ServerHandler for MyServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
    }

    async fn list_tools(
        &self,
        req: Option<PaginatedRequestParams>,
        ctx: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        let find_schema = object!({
            "type":"object",
            "properties":{
                "database":{"type":"string"},
                "collection":{"type":"string"},
                "filter":{"type":"object"}
            },
            "required":[
                "database",
                "collection",
                "filter"
            ]
        });
        let find_tool = Tool::new("find", "Run mongodb find query", find_schema);

        let insert_schema = object!({
            "type":"object",
            "properties":{
                "database":{"type":"string"},
                "collection":{"type":"string"},
                "data":{
                    "type":"array",
                    "items": {
                        "type": "object"
                    }
                }
            },
            "required":[
                "database",
                "collection",
                "data"
            ]
        });
        let insert_tool = Tool::new("insert", "Run mongodb insert many query", insert_schema);

        let res = ListToolsResult {
            tools: vec![find_tool, insert_tool],
            ..Default::default()
        };
        Ok(res)
    }

    async fn call_tool(
        &self,
        req: CallToolRequestParams,
        ctx: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        match req.name.into_owned().as_str() {
            "find" => {
                let database = req
                    .arguments
                    .as_ref()
                    .and_then(|x| x["database"].as_str())
                    .ok_or(rmcp::ErrorData::invalid_params("database", None))?;
                let collection = req
                    .arguments
                    .as_ref()
                    .and_then(|x| x["collection"].as_str())
                    .ok_or(rmcp::ErrorData::invalid_params("collection", None))?;
                let filter = req
                    .arguments
                    .as_ref()
                    .and_then(|x| x["filter"].as_object())
                    .ok_or(rmcp::ErrorData::invalid_params("filter", None))?;
                let filter: Document =
                    mongodb::bson::from_bson(mongodb::bson::to_bson(filter).unwrap()).unwrap();
                let coll = self
                    .mongo
                    .database(database)
                    .collection::<Document>(collection);

                let mut cursor = coll.find(filter).await.unwrap();

                let mut docs = Vec::new();

                while cursor.advance().await.unwrap() {
                    docs.push(cursor.deserialize_current().unwrap());
                }

                let text = serde_json::to_string_pretty(&docs).unwrap();

                Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
            }
            "insert" => {
                let database = req
                    .arguments
                    .as_ref()
                    .and_then(|x| x["database"].as_str())
                    .ok_or(rmcp::ErrorData::invalid_params("database", None))?;
                let collection = req
                    .arguments
                    .as_ref()
                    .and_then(|x| x["collection"].as_str())
                    .ok_or(rmcp::ErrorData::invalid_params("collection", None))?;
                let data = req
                    .arguments
                    .as_ref()
                    .and_then(|x| x["data"].as_array())
                    .ok_or(rmcp::ErrorData::invalid_params("data", None))?;
                let data: Vec<Document> =
                    mongodb::bson::from_bson(mongodb::bson::to_bson(data).unwrap()).unwrap();
                let coll = self
                    .mongo
                    .database(database)
                    .collection::<Document>(collection);

                let res = coll.insert_many(data).await.unwrap();

                let text = serde_json::to_string_pretty(&res).unwrap();

                Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
            }
            _ => Ok(CallToolResult::default()),
        }
    }
}
