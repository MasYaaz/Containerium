use futures::StreamExt;
use futures::stream::BoxStream;
use http_body_util::Either;
use http_body_util::Full;

pub enum Images {
    Docker(bollard::Docker),
    Podman(podman_api::api::Images),
}

impl Images {
    pub fn get(&self, id: impl Into<String>) -> crate::api::Image {
        match self {
            Self::Docker(docker) => crate::api::Image::Docker {
                docker: docker.clone(),
                id: id.into(),
            },
            Self::Podman(images) => crate::api::Image::Podman(images.get(id.into())),
        }
    }
}

impl Images {
    pub fn build(
        &self,
        opts: crate::opts::ImageBuildOpts,
    ) -> anyhow::Result<BoxStream<'_, anyhow::Result<crate::dto::ImageBuildReport>>> {
        match self {
            Self::Docker(docker) => {
                // TODO: as podman_api builds the body itself with blocking methods we have to do the same here
                let body = {
                    let mut builder = tar::Builder::new(Vec::new());

                    builder.append_dir_all(".", &opts.path)?;
                    builder.finish()?;
                    builder.into_inner()?
                };

                Ok(async_stream::stream! {
                    let mut image_id = None;
                    // after Docker sends the "aux" elem there are 2 elems remaining before we can close the stream
                    let mut elem_countdown = 2;

                    let mut stream =
                        docker.build_image(opts, None, Some(Either::Left(Full::new(body.into()))));

                    while let Some(item) = stream.next().await {
                        match item {
                            Ok(item) => {
                                if let Some(aux) = item.aux {
                                    image_id = aux.id;
                                    continue;
                                }
                                if let Some(error_detail) = item.error_detail {
                                    yield Ok(crate::dto::ImageBuildReport::Error {
                                        message: error_detail.message.unwrap_or_default(),
                                    })
                                } else if let Some(line) = item.stream {
                                    yield Ok(crate::dto::ImageBuildReport::Streaming { line })
                                }

                                if image_id.is_some() {
                                    elem_countdown -= 1;
                                    if elem_countdown == 0 {
                                        break;
                                    }
                                }
                            }
                            Err(e) => yield Err(anyhow::Error::from(e)),
                        }
                    }

                    if let Some(image_id) = image_id {
                        yield Ok(crate::dto::ImageBuildReport::Finished { image_id })
                    }
                }
                .boxed())
            }
            Self::Podman(images) => {
                images
                    .build(&opts.into())
                    .map_err(anyhow::Error::from)
                    .map(|mut stream| {
                        async_stream::stream! {
                            let mut last_line = None;

                            while let Some(item) = stream.next().await {
                                match item {
                                    Ok(item) => {
                                        last_line = Some(item.stream.clone());
                                        yield Ok(crate::dto::ImageBuildReport::Streaming {
                                            line: item.stream,
                                        })
                                    }
                                    Err(e) => yield Err(anyhow::Error::from(e)),
                                }
                            }

                            if let Some(mut last_line) = last_line {
                                last_line.truncate(last_line.trim_end().len());

                                yield Ok(crate::dto::ImageBuildReport::Finished {
                                    image_id: last_line,
                                })
                            }
                        }
                        .boxed()
                    })
            }
        }
    }

    pub async fn list(&self) -> anyhow::Result<Vec<crate::dto::ImageSummary>> {
        match self {
            Self::Docker(docker) => docker
                .list_images(Some(bollard::query_parameters::ListImagesOptions {
                    all: true,
                    ..Default::default()
                }))
                .await
                .map_err(anyhow::Error::from)
                .map(|summaries| summaries.into_iter().map(Into::into).collect()),
            Self::Podman(images) => images
                .list(&podman_api::opts::ImageListOpts::builder().all(true).build())
                .await
                .map_err(anyhow::Error::from)
                .map(|summaries| summaries.into_iter().map(Into::into).collect()),
        }
    }

    pub async fn prune(
        &self,
        opts: crate::opts::ImagesPruneOpts,
    ) -> anyhow::Result<crate::dto::PruneReport> {
        match self {
            Self::Docker(docker) => docker
                .prune_images(Some(opts))
                .await
                .map_err(anyhow::Error::from)
                .map(Into::into),
            Self::Podman(images) => images
                .prune(&opts.into())
                .await
                .map_err(anyhow::Error::from)
                .map(|report| report.unwrap_or_default().into()),
        }
    }

    pub fn pull(
        &self,
        opts: crate::opts::ImagePullOpts,
    ) -> BoxStream<'_, anyhow::Result<crate::dto::ImagePullReport>> {
        match self {
            Self::Docker(docker) => async_stream::stream! {
                let mut image_id = None;

                let mut stream = docker.create_image(Some(opts), None, None);

                while let Some(item) = stream.next().await {
                    match item {
                        Ok(item) => {
                            if let Some(error_detail) = item.error_detail {
                                yield Ok(crate::dto::ImagePullReport::Error {
                                    message: error_detail.message.unwrap_or_default(),
                                });
                            } else if let Some(line) = item.status {
                                yield Ok(crate::dto::ImagePullReport::Streaming {
                                    line: format!("{line}\n"),
                                });

                                if image_id.is_some() {
                                    break;
                                } else if line.starts_with("Digest: ") {
                                    image_id = Some(line.split_at(8).1.to_owned());
                                }
                            }
                        }
                        Err(e) => yield Err(anyhow::Error::from(e)),
                    }
                }

                if let Some(image_id) = image_id {
                    yield Ok(crate::dto::ImagePullReport::Finished { image_id })
                }
            }
            .boxed(),

            Self::Podman(images) => async_stream::stream! {
                let mut stream = images.pull(&opts.into());

                while let Some(item) = stream.next().await {
                    match item {
                        Ok(item) => {
                            if let Some(message) = item.error {
                                yield Ok(crate::dto::ImagePullReport::Error { message });
                            } else if let Some(line) = item.stream {
                                yield Ok(crate::dto::ImagePullReport::Streaming { line });
                            } else if let Some(image_id) = item.id {
                                yield Ok(crate::dto::ImagePullReport::Finished { image_id });
                                break;
                            }
                        }
                        Err(e) => yield Err(anyhow::Error::from(e)),
                    }
                }
            }
            .boxed(),
        }
    }

    pub async fn search(
        &self,
        term: String,
        registries: &[String],
    ) -> anyhow::Result<Vec<crate::dto::ImageSearchResponseItem>> {
        match self {
            Self::Docker(docker) => docker
                .search_images(bollard::query_parameters::SearchImagesOptions {
                    term,
                    ..Default::default()
                })
                .await
                .map_err(anyhow::Error::from)
                .map(|items| items.into_iter().map(Into::into).collect()),
            Self::Podman(images) => {
                let terms: Vec<String> = if registries.is_empty() {
                    vec![term]
                } else {
                    registries
                        .iter()
                        .map(|registry| format!("{registry}/{term}"))
                        .collect()
                };
                let mut results = Vec::new();
                let mut first_error = None;
                for term in terms {
                    match images
                        .search(
                            &podman_api::opts::ImageSearchOpts::builder()
                                .term(term)
                                .build(),
                        )
                        .await
                    {
                        Ok(items) => results.extend(
                            items
                                .into_iter()
                                .map(crate::dto::ImageSearchResponseItem::from),
                        ),
                        Err(error) if first_error.is_none() => first_error = Some(error),
                        Err(_) => {}
                    }
                }

                let mut seen = std::collections::HashSet::new();
                results.retain(|item| seen.insert((item.index.clone(), item.name.clone())));
                if results.is_empty()
                    && let Some(error) = first_error
                {
                    return Err(anyhow::Error::from(error));
                }
                Ok(results)
            }
        }
    }
}
