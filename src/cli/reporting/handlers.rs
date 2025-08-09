use std::sync::Arc;

use crate::{
    application::{
        commands::reporting::GenerateReportCommand, dtos::report::ReportOutput,
        services::reporting::ReportingService,
    },
    cli::{app::ReportArgs, formatter::format_list_as_table},
    error::AppError,
};

pub async fn handle_report_command(
    service: Arc<ReportingService>,
    report_args: ReportArgs,
) -> Result<(), AppError> {
    let input = GenerateReportCommand {
        space: report_args.space,
        task: report_args.task,
        from: report_args.from,
        to: report_args.to,
        group_by: report_args.group_by,
    };

    let reports = service.generate_report(input).await?;

    if reports.is_empty() {
        println!("No report data found for the given filters.");
        return Ok(());
    }

    let outputs: Vec<ReportOutput> = reports
        .into_iter()
        .map(|r| ReportOutput {
            task_name: r.task_name,
            space_name: r.space_name,
            total_duration: r.total_duration,
        })
        .collect();

    println!("{}", format_list_as_table(&outputs, "No report data found"));

    Ok(())
}
