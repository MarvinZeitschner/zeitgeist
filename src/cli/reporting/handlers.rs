use std::sync::Arc;

use crate::{
    application::{
        commands::reporting::GenerateReportCommand,
        dtos::report::{ReportSummaryOutput, ReportTaskOutput},
        services::reporting::ReportingService,
    },
    cli::{app::ReportArgs, formatter::format_list_as_table},
    domain::repositories::reporting::ReportResult,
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

    match service.generate_report(input).await? {
        ReportResult::Summary(summary) => {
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
        ReportResult::Task(intervals) => {
            let outputs: Vec<ReportTaskOutput> = intervals
                .into_iter()
                .map(|i| ReportTaskOutput {
                    start_time: i.start_time,
                    end_time: i.end_time,
                    duration: i.duration,
                    comment: i.comment,
                })
                .collect();
            println!("{}", format_list_as_table(&outputs, "No intervals found"));
        }
    }

    Ok(())
}
