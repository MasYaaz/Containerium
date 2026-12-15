use std::collections::HashMap;
use std::time::Duration;

use anyhow::Context;
use bytes::Bytes;
use futures::StreamExt;
use futures::TryStreamExt;
use futures::stream::BoxStream;
use http_body_util::Either;
use http_body_util::Full;

use crate::dto::ContainerInspection;

pub enum Container {
    Docker { docker: bollard::Docker, id: String },
    Podman(podman_api::api::Container),
}

impl Container {
    pub fn id(&self) -> &str {
        match &self {
            Self::Docker { id, .. } => id,
            Self::Podman(container) => container.id().as_ref(),
        }
    }
}

impl Container {
    pub async fn commit(&self, opts: crate::opts::ContainerCommitOpts) -> anyhow::Result<()> {
        match self {
            Self::Docker { docker, id } => docker
                .commit_container(
                    bollard::query_parameters::CommitContainerOptions {
                        container: Some(id.to_owned()),
                        ..opts.into()
                    },
                    bollard::models::ContainerConfig::default(),
                )
                .await
                .map_err(anyhow::Error::from)
                .map(|_| ()),
            Self::Podman(container) => container
                .commit(&opts.into())
                .await
                .map_err(anyhow::Error::from),
        }
    }

    pub fn copy_from(&self, path: String) -> BoxStream<'_, anyhow::Result<Bytes>> {
        match self {
            Self::Docker { docker, id } => docker
                .download_from_container(
                    id,
                    Some(bollard::query_parameters::DownloadFromContainerOptions { path }),
                )
                .map_err(anyhow::Error::from)
                .boxed(),

            Self::Podman(container) => container
                .copy_from(path)
                .map_err(anyhow::Error::from)
                .map_ok(Into::into)
                .boxed(),
        }
    }

    pub async fn copy_to(&self, path: String, buf: Vec<u8>) -> anyhow::Result<()> {
        match self {
            Self::Docker { docker, id } => docker
                .upload_to_container(
                    id,
                    Some(bollard::query_parameters::UploadToContainerOptions {
                        path,
                        ..Default::default()
                    }),
                    Either::Left(Full::new(buf.into())),
                )
                .await
                .map_err(anyhow::Error::from),

            Self::Podman(container) => container
                .copy_to(path, buf.into())
                .await
                .map_err(anyhow::Error::from),
        }
    }

    /// Uploads a single file into the container directory `dir`. The engine
    /// archive endpoints expect a tar stream, so the bytes are packed into a
    /// one-entry archive named `name` automatically.
    pub async fn copy_file_to(
        &self,
        dir: String,
        name: String,
        contents: Vec<u8>,
    ) -> anyhow::Result<()> {
        let archive = crate::archive::pack_file(&name, &contents)?;
        self.copy_to(dir, archive).await
    }

    /// Uploads a prebuilt tar archive into the container directory `dir`.
    /// Files keep the paths they have inside the archive.
    pub async fn copy_archive_to(&self, dir: String, archive: Vec<u8>) -> anyhow::Result<()> {
        self.copy_to(dir, archive).await
    }

    /// Uploads a local `.zip` archive into the container directory `dir` as
    /// a folder named `name`, converting it to tar internally.
    pub async fn copy_zip_to(&self, dir: String, name: String, zip: Vec<u8>) -> anyhow::Result<()> {
        let archive = crate::archive::tar_from_zip(&zip, &name)?;
        self.copy_to(dir, archive).await
    }

    /// Uploads a local directory into the container directory `dir` as a
    /// folder named `name`, packing it into a tar archive internally.
    pub async fn copy_dir_to(
        &self,
        dir: String,
        name: String,
        source: std::path::PathBuf,
    ) -> anyhow::Result<()> {
        let archive = tokio::task::spawn_blocking(move || crate::archive::pack_dir(&name, &source))
            .await
            .context("packing directory")??;
        self.copy_to(dir, archive).await
    }

    /// Downloads the file at `path` and returns its bytes, unpacking the tar
    /// archive returned by the engine instead of exposing it to the caller.
    pub async fn copy_file_from(&self, path: String) -> anyhow::Result<(String, Vec<u8>)> {
        let mut stream = self.copy_from(path);
        let mut archive = Vec::new();
        while let Some(chunk) = stream.next().await {
            archive.extend_from_slice(&chunk?);
        }
        crate::archive::unpack_file(&archive)
    }

    /// Downloads `path` (either a file or a directory) as a zip archive,
    /// converting the engine's tar stream internally so callers can write
    /// the result directly to a local `.zip` file.
    pub async fn copy_zip_from(
        &self,
        path: String,
        name: &str,
        is_dir: bool,
    ) -> anyhow::Result<Vec<u8>> {
        let mut stream = self.copy_from(path);
        let mut archive = Vec::new();
        while let Some(chunk) = stream.next().await {
            archive.extend_from_slice(&chunk?);
        }
        crate::archive::zip_from_tar(&archive, name, is_dir)
    }

    pub async fn create_exec(
        &self,
        opts: crate::opts::ExecCreateOpts,
    ) -> anyhow::Result<crate::api::Exec> {
        match self {
            Self::Docker { docker, id } => docker
                .create_exec(id, opts)
                .await
                .map_err(anyhow::Error::from)
                .map(|res| crate::api::Exec::Docker {
                    docker: docker.clone(),
                    id: res.id,
                }),

            Self::Podman(container) => container
                .create_exec(&opts.into())
                .await
                .map_err(anyhow::Error::from)
                .map(crate::api::Exec::Podman),
        }
    }

    async fn exec_output(
        &self,
        command: Vec<String>,
    ) -> anyhow::Result<(String, String, Option<i64>)> {
        let exec = self
            .create_exec(crate::opts::ExecCreateOpts {
                attach_stderr: Some(true),
                attach_stdout: Some(true),
                attach_stdin: Some(false),
                tty: Some(false),
                command,
            })
            .await?;

        let (mut reader, _writer) = exec
            .start(false)
            .await?
            .into_attached()
            .ok_or_else(|| anyhow::anyhow!("exec output is not attached"))?
            .split();

        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        while let Some(chunk) = reader.next().await {
            match chunk? {
                crate::conn::TtyChunk::StdOut(bytes) => stdout.extend_from_slice(&bytes),
                crate::conn::TtyChunk::StdErr(bytes) => stderr.extend_from_slice(&bytes),
                crate::conn::TtyChunk::StdIn(_) => {}
            }
        }

        let exit_code = exec.exit_code().await.ok().flatten();
        Ok((
            String::from_utf8_lossy(&stdout).into_owned(),
            String::from_utf8_lossy(&stderr).into_owned(),
            exit_code,
        ))
    }

    pub async fn list_directory(&self, dir: &str) -> anyhow::Result<Vec<crate::dto::VolumeEntry>> {
        let (stdout, stderr, exit_code) = self
            .exec_output(vec![
                "sh".to_owned(),
                "-c".to_owned(),
                DIRECTORY_LISTING_SCRIPT.to_owned(),
                "sh".to_owned(),
                dir.to_owned(),
            ])
            .await?;

        if exit_code.is_some_and(|code| code != 0) {
            let message = stderr.trim();
            anyhow::bail!(
                "cannot list {dir}: {}",
                if message.is_empty() {
                    "unknown error"
                } else {
                    message
                }
            );
        }

        Ok(parse_directory_listing(&stdout))
    }

    /// Removes a file or directory (recursively) inside the container.
    pub async fn delete_path(&self, path: &str) -> anyhow::Result<()> {
        let (_, stderr, exit_code) = self
            .exec_output(vec![
                "sh".to_owned(),
                "-c".to_owned(),
                DELETE_PATH_SCRIPT.to_owned(),
                "sh".to_owned(),
                path.to_owned(),
            ])
            .await?;

        if exit_code.is_some_and(|code| code != 0) {
            let message = stderr.trim();
            anyhow::bail!(
                "cannot delete {path}: {}",
                if message.is_empty() {
                    "unknown error"
                } else {
                    message
                }
            );
        }
        Ok(())
    }

    pub async fn generate_kube_yaml(&self, service: bool) -> anyhow::Result<String> {
        match self {
            Self::Docker { .. } => {
                anyhow::bail!("kube generation is not supported by the Docker API")
            }
            Self::Podman(container) => container
                .generate_kube_yaml(service)
                .await
                .map_err(anyhow::Error::from),
        }
    }

    pub async fn healthcheck(&self) -> anyhow::Result<()> {
        match self {
            Self::Docker { .. } => {
                anyhow::bail!("manual health checks are not supported by the Docker API")
            }
            Self::Podman(container) => container
                .healthcheck()
                .await
                .map_err(anyhow::Error::from)
                .map(|_| ()),
        }
    }

    pub async fn inspect(&self) -> anyhow::Result<crate::dto::ContainerInspection> {
        match self {
            Self::Docker { docker, id } => {
                let mut summaries = docker
                    .list_containers(Some(bollard::query_parameters::ListContainersOptions {
                        all: true,
                        filters: Some(HashMap::from([("id".to_owned(), vec![id.clone()])])),
                        ..Default::default()
                    }))
                    .await?;

                let summary = summaries
                    .pop()
                    .ok_or_else(|| anyhow::anyhow!("container was not found"))?;

                docker
                    .inspect_container(
                        id,
                        Some(bollard::query_parameters::InspectContainerOptions { size: true }),
                    )
                    .await
                    .map_err(anyhow::Error::from)
                    .map(|inspection| ContainerInspection::from_docker(summary.image, inspection))
            }
            Self::Podman(container) => container
                .inspect()
                .await
                .map_err(anyhow::Error::from)
                .map(Into::into),
        }
    }

    pub async fn json(&self) -> anyhow::Result<String> {
        match self {
            Self::Docker { docker, id } => docker
                .inspect_container(
                    id,
                    Some(bollard::query_parameters::InspectContainerOptions { size: true }),
                )
                .await
                .map_err(anyhow::Error::from)
                .and_then(|response| {
                    serde_json::to_string_pretty(&response).map_err(anyhow::Error::from)
                }),

            Self::Podman(container) => container
                .inspect()
                .await
                .map_err(anyhow::Error::from)
                .and_then(|response| {
                    serde_json::to_string_pretty(&response).map_err(anyhow::Error::from)
                }),
        }
    }

    pub async fn kill(&self) -> anyhow::Result<()> {
        match self {
            Self::Docker { docker, id } => docker
                .kill_container(id, None)
                .await
                .map_err(anyhow::Error::from),
            Self::Podman(container) => container.kill().await.map_err(anyhow::Error::from),
        }
    }

    pub fn logs(
        &self,
        opts: crate::opts::LogsOpts,
    ) -> BoxStream<'_, anyhow::Result<crate::conn::TtyChunk>> {
        match self {
            Self::Docker { docker, id } => docker
                .logs(id, Some(opts.into()))
                .map_err(anyhow::Error::from)
                .map_ok(Into::into)
                .boxed(),
            Self::Podman(container) => container
                .logs(&opts.into())
                .map_err(anyhow::Error::from)
                .map_ok(Into::into)
                .boxed(),
        }
    }

    pub async fn pause(&self) -> anyhow::Result<()> {
        match self {
            Self::Docker { docker, id } => docker
                .pause_container(id)
                .await
                .map_err(anyhow::Error::from),
            Self::Podman(container) => container.pause().await.map_err(anyhow::Error::from),
        }
    }

    pub async fn remove(&self, force: bool) -> anyhow::Result<()> {
        match self {
            Self::Docker { docker, id } => docker
                .remove_container(
                    id,
                    Some(bollard::query_parameters::RemoveContainerOptions {
                        force,
                        ..Default::default()
                    }),
                )
                .await
                .map_err(anyhow::Error::from),

            Self::Podman(container) => container
                .delete(
                    &podman_api::opts::ContainerDeleteOpts::builder()
                        .force(force)
                        .build(),
                )
                .await
                .map_err(anyhow::Error::from),
        }
    }

    pub async fn start(&self) -> anyhow::Result<()> {
        match self {
            Self::Docker { docker, id } => docker
                .start_container(id, None)
                .await
                .map_err(anyhow::Error::from),
            Self::Podman(container) => container.start(None).await.map_err(anyhow::Error::from),
        }
    }

    pub async fn stop(&self) -> anyhow::Result<()> {
        match self {
            Self::Docker { docker, id } => docker
                .stop_container(id, None)
                .await
                .map_err(anyhow::Error::from),
            Self::Podman(container) => container
                .stop(&Default::default())
                .await
                .map_err(anyhow::Error::from),
        }
    }

    pub fn top_stream(&self, delay: usize) -> BoxStream<'_, anyhow::Result<crate::dto::Top>> {
        match self {
            Self::Docker { docker, id } => async_stream::stream! {
                let mut timer = tokio::time::interval(Duration::from_secs(delay as u64));

                loop {
                    timer.tick().await;

                    yield docker
                        .top_processes(
                            id,
                            Some(bollard::query_parameters::TopOptions {
                                ps_args: "-o user,pid,ppid,pcpu,etime,tty,time,args".to_owned(),
                            }),
                        )
                        .await
                }
            }
            .map_err(anyhow::Error::from)
            .map_ok(Into::into)
            .boxed(),
            Self::Podman(container) => container
                .top_stream(
                    &podman_api::opts::ContainerTopOpts::builder()
                        .delay(delay)
                        .ps_args("user,pid,ppid,pcpu,etime,tty,time,args")
                        .build(),
                )
                .map_err(anyhow::Error::from)
                .map_ok(Into::into)
                .boxed(),
        }
    }

    pub async fn rename(&self, name: &str) -> anyhow::Result<()> {
        match self {
            Self::Docker { docker, id } => docker
                .rename_container(
                    id,
                    bollard::query_parameters::RenameContainerOptions {
                        name: name.to_owned(),
                    },
                )
                .await
                .map_err(anyhow::Error::from),
            Self::Podman(container) => container.rename(name).await.map_err(anyhow::Error::from),
        }
    }

    pub async fn restart(&self, force: bool) -> anyhow::Result<()> {
        match self {
            Self::Docker { docker, id } => docker
                .restart_container(
                    id,
                    Some(bollard::query_parameters::RestartContainerOptions {
                        t: force.then_some(0),
                        ..Default::default()
                    }),
                )
                .await
                .map_err(anyhow::Error::from),

            Self::Podman(container) => if force {
                container.restart().await
            } else {
                container.restart_with_timeout(0).await
            }
            .map_err(anyhow::Error::from),
        }
    }

    pub async fn unpause(&self) -> anyhow::Result<()> {
        match self {
            Self::Docker { docker, id } => docker
                .unpause_container(id)
                .await
                .map_err(anyhow::Error::from),
            Self::Podman(container) => container.unpause().await.map_err(anyhow::Error::from),
        }
    }
}

/// Lists the immediate children of a directory inside the container.
/// Each entry is printed as `type\tsize\tname` so the format stays
/// independent of `ls` locale and column settings.
const DIRECTORY_LISTING_SCRIPT: &str = r#"dir="$1"
if [ ! -d "$dir" ]; then
  printf '%s\n' "$dir" >&2
  exit 2
fi
cd -- "$dir" || exit 2
for f in * .[!.]* ..?*; do
  [ -e "$f" ] || [ -L "$f" ] || continue
  if [ -d "$f" ]; then
    kind=d
    size=0
  else
    kind=f
    size=$(stat -c %s "./$f" 2>/dev/null || wc -c < "./$f" 2>/dev/null || echo 0)
    size=$(printf '%s' "$size" | tr -d '[:space:]')
    case "$size" in ''|*[!0-9]*) size=0;; esac
  fi
  printf '%s\t%s\t%s\n' "$kind" "$size" "$f"
done
"#;

const DELETE_PATH_SCRIPT: &str = r#"path="$1"
if [ ! -e "$path" ] && [ ! -L "$path" ]; then
  printf '%s: no such file or directory\n' "$path" >&2
  exit 2
fi
rm -rf -- "$path"
"#;

fn parse_directory_listing(output: &str) -> Vec<crate::dto::VolumeEntry> {
    output
        .lines()
        .filter_map(|line| {
            let mut parts = line.splitn(3, '\t');
            let kind = parts.next()?;
            let size = parts.next()?;
            let name = parts.next()?;
            Some(crate::dto::VolumeEntry {
                name: name.to_owned(),
                is_dir: kind == "d",
                size: size.parse().unwrap_or(0),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_directory_listing_handles_files_and_folders() {
        let entries = parse_directory_listing("d\t0\tsub dir\nf\t42\tfile.txt\nf\t0\thidden\n");
        assert_eq!(entries.len(), 3);
        assert!(entries[0].is_dir);
        assert_eq!(entries[0].name, "sub dir");
        assert!(!entries[1].is_dir);
        assert_eq!(entries[1].size, 42);
        assert_eq!(entries[2].name, "hidden");
    }

    #[test]
    fn parse_directory_listing_skips_malformed_lines() {
        assert!(parse_directory_listing("garbage without tabs").is_empty());
    }
}
