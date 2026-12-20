use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum AudienceVisibility {
    Public,
    Private,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ContentStyle {
    Html,
    Markup,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum BroadcastLifecycleStatus {
    #[default]
    Draft,
    Scheduled,
    Starting,
    Sending,
    Sent,
    Failed,
    Cancelling,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum BroadcastTargetType {
    All,
    Audience,
    Topic,
    Segment,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AbTestMetric {
    OpenRate,
    ClickRate,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AbTestStatus {
    #[default]
    Scheduled,
    Testing,
    Evaluating,
    RollingOut,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum LogicalOperator {
    #[default]
    And,
    Or,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SegmentRuleOperator {
    #[default]
    Equals,
    NotEquals,
    Contains,
    NotContains,
    StartsWith,
    EndsWith,
    GreaterThan,
    LessThan,
    GreaterOrEqual,
    LessOrEqual,
    IsEmpty,
    IsNotEmpty,
    In,
    NotIn,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum TlsPolicy {
    Optional,
    Require,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub enum DnsRecordType {
    #[default]
    CNAME,
    TXT,
    MX,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum EmailStatus {
    #[default]
    Pending,
    Scheduled,
    Sent,
    Delivered,
    Bounced,
    Opened,
    Complaint,
    Failed,
    Suppressed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum BroadcastEmailStatus {
    Pending,
    Sent,
    Delivered,
    Bounced,
    Opened,
    Complaint,
    Failed,
    Suppressed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum EmailType {
    Marketing,
    Transactional,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum InboundEmailStatus {
    #[default]
    Received,
    Processed,
    Bounced,
    Blocked,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum InboundBlocklistType {
    #[default]
    Email,
    Domain,
    Ip,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum ContactUnsubscribeActor {
    #[default]
    User,
    Api,
    Admin,
    Bounce,
    Complaint,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum ActivityAction {
    #[default]
    Requested,
    Sent,
    Delivered,
    Opened,
    Clicked,
    Bounced,
    Complaint,
    Failed,
    Subscribed,
    Unsubscribed,
    Delayed,
    Rejected,
}

impl ActivityAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Requested => "REQUESTED",
            Self::Sent => "SENT",
            Self::Delivered => "DELIVERED",
            Self::Opened => "OPENED",
            Self::Clicked => "CLICKED",
            Self::Bounced => "BOUNCED",
            Self::Complaint => "COMPLAINT",
            Self::Failed => "FAILED",
            Self::Subscribed => "SUBSCRIBED",
            Self::Unsubscribed => "UNSUBSCRIBED",
            Self::Delayed => "DELAYED",
            Self::Rejected => "REJECTED",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum WebhookEventCategory {
    #[default]
    Email,
    Subscription,
    Broadcast,
    Workflow,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WebhookEventType {
    #[serde(rename = "email.sent")]
    EmailSent,
    #[serde(rename = "email.delivered")]
    EmailDelivered,
    #[serde(rename = "email.opened")]
    EmailOpened,
    #[serde(rename = "email.clicked")]
    EmailClicked,
    #[serde(rename = "email.bounced")]
    EmailBounced,
    #[serde(rename = "email.complained")]
    EmailComplained,
    #[serde(rename = "email.rejected")]
    EmailRejected,
    #[serde(rename = "email.delayed")]
    EmailDelayed,
    #[serde(rename = "email.rendering_failed")]
    EmailRenderingFailed,
    #[serde(rename = "contact.subscribed")]
    ContactSubscribed,
    #[serde(rename = "contact.unsubscribed")]
    ContactUnsubscribed,
    #[serde(rename = "broadcast.started")]
    BroadcastStarted,
    #[serde(rename = "broadcast.finished")]
    BroadcastFinished,
    #[serde(rename = "workflow.execution.started")]
    WorkflowExecutionStarted,
    #[serde(rename = "workflow.execution.completed")]
    WorkflowExecutionCompleted,
    #[serde(rename = "workflow.execution.exited")]
    WorkflowExecutionExited,
    #[serde(rename = "workflow.execution.failed")]
    WorkflowExecutionFailed,
    #[serde(rename = "workflow.execution.cancelled")]
    WorkflowExecutionCancelled,
    #[serde(rename = "email.received")]
    EmailReceived,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum EventSource {
    #[default]
    Api,
    System,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum EventDataType {
    String,
    Number,
    Boolean,
    Date,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum WorkflowStatus {
    #[default]
    Draft,
    Active,
    Paused,
    Archived,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WorkflowStepType {
    SendEmail,
    Delay,
    WaitForEvent,
    Condition,
    UpdateContact,
    Split,
    Webhook,
    AddToAudience,
    RemoveFromAudience,
    DeleteContact,
    Exit,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WorkflowTriggerType {
    Event,
    Segment,
    Date,
    ContactUpdated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WorkflowRuleOperator {
    Equals,
    NotEquals,
    Contains,
    NotContains,
    StartsWith,
    EndsWith,
    GreaterThan,
    LessThan,
    GreaterOrEqual,
    LessOrEqual,
    IsEmpty,
    IsNotEmpty,
    In,
    NotIn,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum WorkflowLogicalOperator {
    And,
    Or,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum WorkflowSegmentTransition {
    Entered,
    Left,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum WorkflowDateRepeat {
    None,
    Yearly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum WorkflowEntryMode {
    Once,
    Every,
    Throttle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum WorkflowWeekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum WorkflowSplitMetric {
    Opened,
    Clicked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum WorkflowWebhookMethod {
    Post,
    Put,
    Patch,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum WorkflowWebhookFailure {
    Continue,
    Fail,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum WorkflowPendingAction {
    Send,
    Skip,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum WorkflowExecutionStatus {
    #[default]
    Running,
    Waiting,
    Completed,
    Exited,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WorkflowExecutionStepStatus {
    #[default]
    Pending,
    Completed,
    Skipped,
    Failed,
    TimedOut,
    Received,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub enum BroadcastStatusWarningType {
    #[default]
    #[serde(rename = "FAILED_EMAILS")]
    FailedEmails,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum ActivityType {
    #[default]
    Email,
    Subscription,
}

impl ActivityType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Email => "EMAIL",
            Self::Subscription => "SUBSCRIPTION",
        }
    }
}

impl BroadcastLifecycleStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Scheduled => "SCHEDULED",
            Self::Starting => "STARTING",
            Self::Sending => "SENDING",
            Self::Sent => "SENT",
            Self::Failed => "FAILED",
            Self::Cancelling => "CANCELLING",
            Self::Cancelled => "CANCELLED",
        }
    }
}

impl InboundEmailStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Received => "RECEIVED",
            Self::Processed => "PROCESSED",
            Self::Bounced => "BOUNCED",
            Self::Blocked => "BLOCKED",
            Self::Failed => "FAILED",
        }
    }
}

impl WorkflowStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Active => "ACTIVE",
            Self::Paused => "PAUSED",
            Self::Archived => "ARCHIVED",
        }
    }
}

impl WorkflowExecutionStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "RUNNING",
            Self::Waiting => "WAITING",
            Self::Completed => "COMPLETED",
            Self::Exited => "EXITED",
            Self::Failed => "FAILED",
            Self::Cancelled => "CANCELLED",
        }
    }
}

impl WebhookEventCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Email => "EMAIL",
            Self::Subscription => "SUBSCRIPTION",
            Self::Broadcast => "BROADCAST",
            Self::Workflow => "WORKFLOW",
        }
    }
}
