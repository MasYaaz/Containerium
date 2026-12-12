#[derive(Clone, Default)]
pub struct ContainerCommitOpts {
    pub author: Option<String>,
    pub changes: Vec<String>,
    pub comment: Option<String>,
    pub format: Option<String>,
    pub pause: bool,
    pub repo: Option<String>,
    pub tag: Option<String>,
}

impl From<ContainerCommitOpts> for bollard::query_parameters::CommitContainerOptions {
    fn from(value: ContainerCommitOpts) -> Self {
        Self {
            author: value.author,
            changes: Some(value.changes.join(" ")).filter(|changes| !changes.is_empty()),
            comment: value.comment,
            pause: value.pause,
            repo: value.repo,
            tag: value.tag,
            ..Default::default()
        }
    }
}

impl From<ContainerCommitOpts> for podman_api::opts::ContainerCommitOpts {
    fn from(value: ContainerCommitOpts) -> podman_api::opts::ContainerCommitOpts {
        let mut builder = podman_api::opts::ContainerCommitOpts::builder()
            .changes(value.changes)
            .pause(value.pause);

        if let Some(author) = value.author {
            builder = builder.author(author);
        }
        if let Some(comment) = value.comment {
            builder = builder.comment(comment);
        }
        if let Some(format) = value.format {
            builder = builder.format(format);
        }
        if let Some(repo) = value.repo {
            builder = builder.repo(repo);
        }
        if let Some(tag) = value.tag {
            builder = builder.tag(tag);
        }

        builder.build()
    }
}
