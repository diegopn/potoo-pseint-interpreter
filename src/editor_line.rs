use crate::{SourceConstruct, SourceSymbol, call_arguments, source_info};

/// Structural information for a source line. Locations are one-based.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorConstruct {
    Program,
    Function,
    Procedure,
    VariableDeclaration,
    Assignment,
    Call,
    MethodCall,
    Import,
    Input,
    Output,
    Decision,
    Loop,
    Return,
    Unrecognized,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorCall {
    pub receiver: Option<String>,
    pub member: String,
    pub arguments: Vec<String>,
    pub library: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditorDimension {
    pub lower_bound: Option<i64>,
    pub upper_bound: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorSymbol {
    pub name: String,
    pub type_name: String,
    pub is_constant: bool,
    pub by_reference: bool,
    pub dimensions: Vec<EditorDimension>,
    pub initializer: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorLineAnalysis {
    pub line: usize,
    pub column: usize,
    /// The surrounding program was invalid, but the selected fragment parsed.
    pub recovered: bool,
    pub construct: EditorConstruct,
    pub name: Option<String>,
    pub return_type: Option<String>,
    pub parameters: Vec<EditorSymbol>,
    pub variables: Vec<EditorSymbol>,
    pub call: Option<EditorCall>,
}

fn symbol(item: SourceSymbol) -> EditorSymbol {
    let type_name = item.type_name.unwrap_or_else(|| {
        if item.dimensions.is_empty() {
            "?".to_owned()
        } else {
            "não especificado".to_owned()
        }
    });
    EditorSymbol {
        name: item.name,
        type_name,
        is_constant: false,
        by_reference: item.by_reference,
        dimensions: item
            .dimensions
            .into_iter()
            .map(|upper_bound| EditorDimension {
                lower_bound: Some(1),
                upper_bound,
            })
            .collect(),
        initializer: None,
    }
}

/// Inspects a line using the parser, including a validated fragment in incomplete source.
pub fn editor_line(source: &str, line: usize) -> Option<EditorLineAnalysis> {
    let info = source_info(source, line)?;
    let construct = match info.construct {
        SourceConstruct::Program => EditorConstruct::Program,
        SourceConstruct::Function => EditorConstruct::Function,
        SourceConstruct::Procedure => EditorConstruct::Procedure,
        SourceConstruct::VariableDeclaration => EditorConstruct::VariableDeclaration,
        SourceConstruct::Assignment => EditorConstruct::Assignment,
        SourceConstruct::Call => EditorConstruct::Call,
        SourceConstruct::Input => EditorConstruct::Input,
        SourceConstruct::Output => EditorConstruct::Output,
        SourceConstruct::Decision => EditorConstruct::Decision,
        SourceConstruct::Loop => EditorConstruct::Loop,
    };
    let call = if matches!(construct, EditorConstruct::Call | EditorConstruct::Input) {
        info.name.clone().map(|member| EditorCall {
            receiver: None,
            member,
            arguments: call_arguments(source, info.line, info.column),
            library: None,
        })
    } else {
        None
    };
    Some(EditorLineAnalysis {
        line: info.line,
        column: info.column,
        recovered: info.recovered,
        construct,
        name: info.name,
        return_type: None,
        parameters: info.parameters.into_iter().map(symbol).collect(),
        variables: info.variables.into_iter().map(symbol).collect(),
        call,
    })
}
