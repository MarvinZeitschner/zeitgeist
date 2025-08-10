use std::sync::Arc;

use crate::{
    application::{
        commands::reporting::GenerateReportCommand,
        dtos::report::{GroupedReportSummaryOutput, ReportSummaryOutput},
        services::reporting::ReportingService,
    },
    cli::{app::{GroupByArgs, ReportArgs}, formatter::format_list_as_table},
    domain::repositories::reporting::GroupBy,
    error::AppError,
};

pub async fn handle_report_command(
    service: Arc<ReportingService>,
    report_args: ReportArgs,
) -> Result<(), AppError> {
    let domain_group_by = match report_args.group_by {
        Some(GroupByArgs::Daily) => Some(GroupBy::Daily),
        Some(GroupByArgs::Weekly) => Some(GroupBy::Weekly),
        Some(GroupByArgs::Monthly) => Some(GroupBy::Monthly),
        _ => None,
    };

    let input = GenerateReportCommand {
        space: report_args.space.clone(),
        task: report_args.task.clone(),
        from: report_args.from,
        to: report_args.to,
        group_by: domain_group_by,
    };

    let summary = service.generate_report(input).await?;

    if report_args.group_by.is_some() {
        let outputs: Vec<GroupedReportSummaryOutput> = summary
            .into_iter()
            .map(|r| GroupedReportSummaryOutput {
                date: r.group_key.unwrap_or_default(),
                task_name: r.task_name,
                space_name: r.space_name,
                total_duration: r.total_duration,
            })
            .collect();
        println!("{}", format_list_as_table(&outputs, "No report data found"));
    } else {
        let outputs: Vec<ReportSummaryOutput> = summary
            .into_iter()
            .map(|r| ReportSummaryOutput {
                task_name: r.task_name,
                space_name: r.space_name,
                total_duration: r.total_duration,
            })
            .collect();
        println!("{}", format_list_as_table(&outputs, "No report data found"));
    }

    Ok(())
}
