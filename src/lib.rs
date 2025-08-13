// crux_ai/core/crux-shared-types/src/code_topology.rs

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct GraphMetadata {
    pub language: Option<String>,
    pub file_path: Option<String>,
    // Other metadata like parsing options, tool versions, etc.
    pub custom_meta: Option<Value>,
}
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum NodeType {
    // Structural
    File,
    Module,
    Package,

    // Declarations
    ClassDefinition,
    FunctionDefinition,
    MethodDefinition,
    InterfaceDefinition,
    EnumDefinition,
    StructDefinition,
    TypeAlias,
    VariableDeclaration, // For global, local, static variables
    ConstantDeclaration,
    Parameter, // Function/method parameter

    // Statements
    Block, // A sequence of statements
    ExpressionStatement,
    IfStatement,
    ElseIfClause, // Explicit node for else-if
    ElseClause,   // Explicit node for else
    ForLoop,
    WhileLoop,
    DoWhileLoop,
    SwitchStatement,
    SwitchCase,
    BreakStatement,
    ContinueStatement,
    ReturnStatement,
    TryStatement,
    CatchClause,
    FinallyClause,
    ThrowStatement,
    ImportStatement,
    ExportStatement,

    // Expressions
    CallExpression,
    MemberExpression, // e.g., object.property
    ArrayExpression,
    ObjectExpression,        // or StructLiteral, MapLiteral
    BinaryExpression,        // e.g., a + b
    UnaryExpression,         // e.g., !flag, -value
    UpdateExpression,        // e.g., i++
    AssignmentExpression,    // e.g., x = y
    ConditionalExpression,   // ternary: condition ? then_expr : else_expr
    NewExpression,           // e.g., new MyClass()
    ArrowFunctionExpression, // For languages like JS/TS
    LambdaExpression,        // Generic lambda

    // Literals & Identifiers
    Identifier, // Variable names, function names etc.
    StringLiteral,
    NumericLiteral,
    BooleanLiteral,
    NullLiteral,
    RegexLiteral,
    TemplateLiteral, // e.g., `hello ${name}` in JS

    // Comments & Other
    Comment,
    Annotation, // Or Decorator
    PreprocessorDirective,

    // Generic/Placeholder
    Unknown,
    ErrorNode, // To represent parsing errors gracefully
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Hash)]
pub enum EdgeType {
    // Structural & Containment
    Contains,     // e.g., File contains Class, Class contains Method
    DefinesScope, // e.g., Function defines a scope

    // Declarations & Definitions
    Defines,     // e.g., Scope defines Variable, Function defines Parameter
    Declares,    // For forward declarations if distinct from Defines
    Initializes, // e.g., VariableDeclaration initializes with Expression

    // Usage & References
    Uses,             // e.g., Statement uses Variable
    ReferencesSymbol, // Generic symbol reference

    // Call Graph
    Calls,   // e.g., FunctionA calls FunctionB
    MayCall, // For potential/dynamic calls

    // Control Flow
    ControlFlow,  // Sequential execution, conditional branches
    ConditionOf,  // e.g., Expression is ConditionOf IfStatement
    ThenBranchOf, // e.g., Block is ThenBranchOf IfStatement
    ElseBranchOf, // e.g., Block is ElseBranchOf IfStatement
    IteratesOver, // e.g., ForLoop iterates over Expression (collection)
    LoopBodyOf,   // e.g., Block is LoopBodyOf ForLoop/WhileLoop
    ReturnsFrom,  // e.g., ReturnStatement returns from FunctionDefinition
    Throws,       // e.g., Statement throws Expression (exception)
    Catches,      // e.g., CatchClause catches ExceptionType

    // Data Flow
    DataFlow,         // Tracks the flow of data/values
    ParameterPassing, // From CallExpression argument to Function Parameter
    ReturnValue,      // From ReturnStatement to CallExpression result

    // Inheritance & Typing
    InheritsFrom, // e.g., ClassA inherits from ClassB
    Implements,   // e.g., ClassA implements InterfaceB
    HasType,      // e.g., Variable has type TypeNode
    ReturnTypeOf, // e.g., TypeNode is ReturnTypeOf FunctionDefinition
    InstanceOf,   // e.g., Object is InstanceOf Class

    // Imports & Exports
    Imports, // e.g., File imports Module/Symbol
    Exports, // e.g., File exports Symbol

    // Annotations/Decorators
    Annotates, // e.g., Annotation annotates Class/Method
    Decorates,

    // Syntactic Structure (AST-like parent/child if needed, often covered by Contains)
    ChildOf,     // Generic child relationship if not covered by Contains
    NextSibling, // For ordered elements within a block

    // Semantic Relationships
    AssociatedWith, // Generic association
    RefersTo,       // More specific than Uses, e.g., for documentation links

    // Special
    ErrorEdge, // To connect ErrorNodes or indicate problematic links
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SourceSpan {
    pub file_id: String, // Could be a path or a unique ID if graph spans multiple files
    pub start_line: u32,
    pub start_column: u32,
    pub end_line: u32,
    pub end_column: u32,
    // Optional: byte offsets
    // pub start_byte: u32,
    // pub end_byte: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct CodeNode {
    pub id: String, // Unique identifier (e.g., UUID)
    pub node_type: NodeType,
    pub label: Option<String>, // Human-readable label (e.g., function name, variable name)
    pub source_span: Option<SourceSpan>,
    // Flexible properties bag for type-specific attributes.
    // Examples:
    // For FunctionDefinition: { "name": "myFunc", "parameters": ["param1_id", "param2_id"], "return_type": "string" }
    // For VariableDeclaration: { "name": "myVar", "v_type": "int", "is_mutable": true }
    // For IfStatement: { "condition_node_id": "expr_id", "then_branch_node_id": "block_id_1" }
    pub properties: Value, // Using serde_json::Value for flexibility
    // New: Optional semantic embedding for this code node
    pub embedding: Option<Vec<f32>>,
    // New: Optional manifold coordinates for this code node
    pub manifold_coords: Option<crux_manifold_engine::torus::TorusCoordinates>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct CodeEdge {
    pub id: String,             // Unique identifier (e.g., UUID)
    pub source_node_id: String, // ID of the source CodeNode
    pub target_node_id: String, // ID of the target CodeNode
    pub edge_type: EdgeType,
    pub label: Option<String>, // Optional human-readable label for the edge
    // Flexible properties for edge-specific attributes, e.g., for ControlFlow, {"condition": true/false}
    pub properties: Value,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct CodeGraph {
    pub id: String, // Unique ID for the graph itself
    pub metadata: Option<GraphMetadata>,
    pub nodes: Vec<CodeNode>,
    pub edges: Vec<CodeEdge>,
    // Optional: Store nodes and edges in HashMaps for faster lookups by ID if needed during processing
    // #[serde(skip)]
    // node_map: HashMap<String, CodeNode>,
    // #[serde(skip)]
    // edge_map: HashMap<String, CodeEdge>,
}

impl CodeGraph {
    pub fn new(id: String, metadata: Option<GraphMetadata>) -> Self {
        CodeGraph {
            id,
            metadata,
            nodes: Vec::new(),
            edges: Vec::new(),
        }
    }

    pub fn add_node(&mut self, node: CodeNode) {
        self.nodes.push(node);
    }

    pub fn add_edge(&mut self, edge: CodeEdge) {
        self.edges.push(edge);
    }

    // Example: Find a node by ID
    pub fn get_node(&self, node_id: &str) -> Option<&CodeNode> {
        self.nodes.iter().find(|n| n.id == node_id)
    }

    // Example: Find edges originating from a node
    pub fn get_outgoing_edges(&self, node_id: &str) -> Vec<&CodeEdge> {
        self.edges
            .iter()
            .filter(|e| e.source_node_id == node_id)
            .collect()
    }

    // Example: Find edges targeting a node
    pub fn get_incoming_edges(&self, node_id: &str) -> Vec<&CodeEdge> {
        self.edges
            .iter()
            .filter(|e| e.target_node_id == node_id)
            .collect()
    }
}

// Helper functions for creating specific node properties (examples)

pub fn new_function_properties(
    name: String,
    parameters: Vec<String>,
    return_type: Option<String>,
    is_async: bool,
    visibility: Option<String>,
) -> Value {
    let mut props = serde_json::Map::new();
    props.insert("name".to_string(), Value::String(name));
    props.insert(
        "parameter_ids".to_string(),
        Value::Array(parameters.into_iter().map(Value::String).collect()),
    );
    if let Some(rt) = return_type {
        props.insert("return_type_str".to_string(), Value::String(rt));
    }
    props.insert("is_async".to_string(), Value::Bool(is_async));
    if let Some(vis) = visibility {
        props.insert("visibility".to_string(), Value::String(vis));
    }
    Value::Object(props)
}

pub fn new_variable_properties(
    name: String,
    var_type: Option<String>,
    is_mutable: bool,
    initializer_node_id: Option<String>,
) -> Value {
    let mut props = serde_json::Map::new();
    props.insert("name".to_string(), Value::String(name));
    if let Some(vt) = var_type {
        props.insert("type_str".to_string(), Value::String(vt));
    }
    props.insert("is_mutable".to_string(), Value::Bool(is_mutable));
    if let Some(init_id) = initializer_node_id {
        props.insert("initializer_node_id".to_string(), Value::String(init_id));
    }
    Value::Object(props)
}

pub fn new_if_statement_properties(
    condition_node_id: String,
    then_branch_node_id: String,
    else_branch_node_id: Option<String>,
) -> Value {
    let mut props = serde_json::Map::new();
    props.insert(
        "condition_node_id".to_string(),
        Value::String(condition_node_id),
    );
    props.insert(
        "then_branch_node_id".to_string(),
        Value::String(then_branch_node_id),
    );
    if let Some(else_id) = else_branch_node_id {
        props.insert("else_branch_node_id".to_string(), Value::String(else_id));
    }
    Value::Object(props)
}

// Unit tests would go here or in a separate test module.
// These tests would:
// 1. Create instances of these structs.
// 2. Serialize them to JSON strings or serde_json::Value.
// 3. Deserialize them back and assert equality.
// 4. Validate the serialized JSON against the formal JSON Schema.
#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid; // Add this if you use Uuid for IDs directly in tests

    #[test]
    fn test_function_node_serialization() {
        let func_id = Uuid::new_v4().to_string();
        let param1_id = Uuid::new_v4().to_string();

        let func_node = CodeNode {
            id: func_id.clone(),
            node_type: NodeType::FunctionDefinition,
            label: Some("my_function".to_string()),
            source_span: Some(SourceSpan {
                file_id: "test.rs".to_string(),
                start_line: 1,
                start_column: 0,
                end_line: 5,
                end_column: 1,
            }),
            properties: new_function_properties(
                "my_function".to_string(),
                vec![param1_id.clone()],
                Some("i32".to_string()),
                false,
                Some("public".to_string()),
            ),
            embedding: None,
            manifold_coords: None,
        };

        let serialized = serde_json::to_string_pretty(&func_node).unwrap();
        // println!("Serialized Function Node:\n{}", serialized); // For debugging
        let deserialized: CodeNode = serde_json::from_str(&serialized).unwrap();

        assert_eq!(func_node, deserialized);
    }

    #[test]
    fn test_graph_serialization() {
        let graph_id = Uuid::new_v4().to_string();
        let func_id = Uuid::new_v4().to_string();
        let var_id = Uuid::new_v4().to_string();
        // let call_id = Uuid::new_v4().to_string(); // Not used in this simplified test
        let edge1_id = Uuid::new_v4().to_string();

        let mut graph = CodeGraph::new(
            graph_id,
            Some(GraphMetadata {
                language: Some("Rust".to_string()),
                file_path: Some("example.rs".to_string()),
                custom_meta: None,
            }),
        );

        let func_node = CodeNode {
            id: func_id.clone(),
            node_type: NodeType::FunctionDefinition,
            label: Some("do_stuff".to_string()),
            source_span: None,
            properties: new_function_properties("do_stuff".to_string(), vec![], None, false, None),
            embedding: None,
            manifold_coords: None,
        };
        graph.add_node(func_node);

        let var_node = CodeNode {
            id: var_id.clone(),
            node_type: NodeType::VariableDeclaration,
            label: Some("x".to_string()),
            source_span: None,
            properties: new_variable_properties(
                "x".to_string(),
                Some("i32".to_string()),
                true,
                None,
            ),
            embedding: None,
            manifold_coords: None,
        };
        graph.add_node(var_node);

        let edge1 = CodeEdge {
            id: edge1_id.clone(),
            source_node_id: func_id.clone(),
            target_node_id: var_id.clone(),
            edge_type: EdgeType::Contains,
            label: None,
            properties: Value::Null, // Explicitly Value::Null for no properties
        };
        graph.add_edge(edge1);

        let serialized = serde_json::to_string_pretty(&graph).unwrap();
        // println!("Serialized Graph:\n{}", serialized); // For debugging
        let deserialized: CodeGraph = serde_json::from_str(&serialized).unwrap();
        assert_eq!(graph, deserialized);
    }

    #[test]
    fn test_rust_function_graph_representation() {
        let graph_id = Uuid::new_v4().to_string();
        let func_main_id = Uuid::new_v4().to_string();
        let var_x_id = Uuid::new_v4().to_string();
        let func_add_id = Uuid::new_v4().to_string();
        let call_add_id = Uuid::new_v4().to_string();

        let mut graph = CodeGraph::new(
            graph_id,
            Some(GraphMetadata {
                language: Some("Rust".to_string()),
                file_path: Some("src/main.rs".to_string()),
                custom_meta: None,
            }),
        );

        // Node: main function
        let func_main_node = CodeNode {
            id: func_main_id.clone(),
            node_type: NodeType::FunctionDefinition,
            label: Some("main".to_string()),
            source_span: None,
            properties: new_function_properties("main".to_string(), vec![], None, false, None),
            embedding: None,
            manifold_coords: None,
        };
        graph.add_node(func_main_node);

        // Node: variable x
        let var_x_node = CodeNode {
            id: var_x_id.clone(),
            node_type: NodeType::VariableDeclaration,
            label: Some("x".to_string()),
            source_span: None,
            properties: new_variable_properties(
                "x".to_string(),
                Some("i32".to_string()),
                false,
                None,
            ),
            embedding: None,
            manifold_coords: None,
        };
        graph.add_node(var_x_node);

        // Node: add function (external or internal declaration)
        let func_add_node = CodeNode {
            id: func_add_id.clone(),
            node_type: NodeType::FunctionDefinition,
            label: Some("add".to_string()),
            source_span: None,
            properties: new_function_properties(
                "add".to_string(),
                vec!["a".to_string(), "b".to_string()],
                Some("i32".to_string()),
                false,
                None,
            ),
            embedding: None,
            manifold_coords: None,
        };
        graph.add_node(func_add_node);

        // Node: call to add function
        let call_add_node = CodeNode {
            id: call_add_id.clone(),
            node_type: NodeType::CallExpression,
            label: Some("add(1, 2)".to_string()),
            source_span: None,
            properties: serde_json::json!({
                "callee_id": func_add_id.clone(),
                "arguments": [1, 2]
            }),
            embedding: None,
            manifold_coords: None,
        };
        graph.add_node(call_add_node);

        // Edge: main contains x
        graph.add_edge(CodeEdge {
            id: Uuid::new_v4().to_string(),
            source_node_id: func_main_id.clone(),
            target_node_id: var_x_id.clone(),
            edge_type: EdgeType::Contains,
            label: None,
            properties: Value::Null,
        });

        // Edge: main calls add
        graph.add_edge(CodeEdge {
            id: Uuid::new_v4().to_string(),
            source_node_id: func_main_id.clone(),
            target_node_id: call_add_id.clone(),
            edge_type: EdgeType::Calls,
            label: None,
            properties: Value::Null,
        });

        // Edge: call_add refers to func_add
        graph.add_edge(CodeEdge {
            id: Uuid::new_v4().to_string(),
            source_node_id: call_add_id.clone(),
            target_node_id: func_add_id.clone(),
            edge_type: EdgeType::ReferencesSymbol,
            label: None,
            properties: Value::Null,
        });

        let serialized = serde_json::to_string_pretty(&graph).unwrap();
        let deserialized: CodeGraph = serde_json::from_str(&serialized).unwrap();
        assert_eq!(graph, deserialized);

        // Verify some relationships
        let main_node = deserialized.get_node(&func_main_id).unwrap();
        assert_eq!(main_node.node_type, NodeType::FunctionDefinition);

        let outgoing_edges = deserialized.get_outgoing_edges(&func_main_id);
        assert!(outgoing_edges
            .iter()
            .any(|e| e.target_node_id == var_x_id && e.edge_type == EdgeType::Contains));
        assert!(outgoing_edges
            .iter()
            .any(|e| e.target_node_id == call_add_id && e.edge_type == EdgeType::Calls));
    }
}
// Added CodeAnalysis DTOs
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CodeAnalysis {
    pub structure: CodeStructure,
    pub todos: Vec<Todo>,
    pub issues: Vec<Issue>,
    pub metrics: CodeMetrics,
    pub recommendations: Vec<Recommendation>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CodeStructure {
    pub classes: Vec<CodeEntity>,
    pub interfaces: Vec<CodeEntity>,
    pub functions: Vec<CodeEntity>,
    pub methods: Vec<CodeEntity>,
    pub imports: Vec<ImportStatement>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CodeEntity {
    pub name: String,
    pub line: usize,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImportStatement {
    pub statement: String,
    pub line: usize,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Todo {
    pub text: String,
    pub line: usize,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Issue {
    #[serde(rename = "type")]
    pub issue_type: String,
    pub description: String,
    pub line: usize,
    pub severity: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CodeMetrics {
    pub total_lines: usize,
    pub code_lines: usize,
    pub comment_lines: usize,
    pub comment_ratio: f64,
    pub complexity_score: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Recommendation {
    #[serde(rename = "type")]
    pub recommendation_type: String,
    pub priority: String,
    pub description: String,
}
// End Added CodeAnalysis DTOs
