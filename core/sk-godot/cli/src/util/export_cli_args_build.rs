use crate::model::ExportCliArgs;

const NO_MATGEN_FLAG: &str = "--no-matgen";

pub(crate) fn build_export_cli_args(arguments: &[String]) -> ExportCliArgs {
    let run_matgen = !arguments.iter().any(|argument| argument == NO_MATGEN_FLAG);
    let positional = arguments
        .iter()
        .filter(|argument| argument.as_str() != NO_MATGEN_FLAG)
        .cloned()
        .collect();
    ExportCliArgs {
        positional,
        run_matgen,
    }
}
