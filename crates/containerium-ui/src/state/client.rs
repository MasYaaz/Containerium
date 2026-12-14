use std::collections::HashMap;

use containerium_core::domain::ActionState;
use containerium_core::domain::ConnectionInfo;
use containerium_core::domain::EngineType;
use containerium_core::rt::Pipe;
use containerium_core::rt::Promise;
use containerium_engine::Capabilities;
use containerium_engine::Engine;
use containerium_engine::dto;
use containerium_engine::opts;
use futures::StreamExt;
use gpui::Context;
use gpui::EventEmitter;

use super::containers::ContainersStore;
use super::images::ImagesStore;
use super::pods::PodsStore;
use super::volumes::VolumesStore;

#[derive(Debug, Clone)]
pub enum ClientEvent {
    Refreshed,
    ActionSuccess(String),
    Error(String),
}

#[derive(Debug, Clone)]
pub struct ActionItem {
    pub id: u64,
    pub description: String,
    pub state: ActionState,
    pub output: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceAction {
    Start,
    Stop,
    Restart,
    Pause,
    Resume,
}

pub struct ClientEntity {
    connection: ConnectionInfo,
    engine: Engine,
    engine_type: EngineType,
    capabilities: Capabilities,
    info: Option<dto::Info>,
    containers: ContainersStore,
    images: ImagesStore,
    image_search_results: Vec<dto::ImageSearchResponseItem>,
    image_searching: bool,
    image_search_request: u64,
    image_history: Vec<dto::ImageHistoryEntry>,
    pods: PodsStore,
    volumes: VolumesStore,
    actions: Vec<ActionItem>,
    pending_resources: HashMap<String, ResourceAction>,
    next_action_id: u64,
}

impl EventEmitter<ClientEvent> for ClientEntity {}

impl ClientEntity {
    pub fn new(connection: ConnectionInfo, engine: Engine, cx: &mut Context<Self>) -> Self {
        let engine_type = EngineType::from(&engine);
        let capabilities = engine.capabilities();

        let mut entity = Self {
            connection,
            engine,
            engine_type,
            capabilities,
            info: None,
            containers: ContainersStore::default(),
            images: ImagesStore::default(),
            image_search_results: Vec::new(),
            image_searching: false,
            image_search_request: 0,
            image_history: Vec::new(),
            pods: PodsStore::default(),
            volumes: VolumesStore::default(),
            actions: Vec::new(),
            pending_resources: HashMap::new(),
            next_action_id: 1,
        };

        entity.refresh(cx);
        entity
    }

    pub fn connection(&self) -> &ConnectionInfo {
        &self.connection
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    pub fn engine_type(&self) -> EngineType {
        self.engine_type
    }

    pub fn capabilities(&self) -> &Capabilities {
        &self.capabilities
    }

    pub fn info(&self) -> Option<&dto::Info> {
        self.info.as_ref()
    }

    pub fn containers(&self) -> &[dto::Container] {
        self.containers.items()
    }

    pub fn images(&self) -> &[dto::ImageSummary] {
        self.images.items()
    }

    pub fn pods(&self) -> &[dto::PodSummary] {
        self.pods.items()
    }

    pub fn volumes(&self) -> &[dto::Volume] {
        self.volumes.items()
    }

    pub fn container_pending_action(&self, id: &str) -> Option<ResourceAction> {
        self.pending_resources
            .get(&format!("container:{id}"))
            .copied()
    }

    pub fn pod_pending_action(&self, id: &str) -> Option<ResourceAction> {
        self.pending_resources.get(&format!("pod:{id}")).copied()
    }

    pub fn image_search_results(&self) -> &[dto::ImageSearchResponseItem] {
        &self.image_search_results
    }

    pub fn image_searching(&self) -> bool {
        self.image_searching
    }

    pub fn image_history(&self) -> &[dto::ImageHistoryEntry] {
        &self.image_history
    }

    pub fn actions(&self) -> &[ActionItem] {
        &self.actions
    }

    pub fn ongoing_actions_count(&self) -> usize {
        self.actions
            .iter()
            .filter(|a| a.state == ActionState::Ongoing)
            .count()
    }

    pub fn clear_finished_actions(&mut self, cx: &mut Context<Self>) {
        self.actions.retain(|a| a.state == ActionState::Ongoing);
        cx.notify();
    }

    pub fn search_images(&mut self, term: String, registries: Vec<String>, cx: &mut Context<Self>) {
        self.image_search_request = self.image_search_request.wrapping_add(1);
        let request_id = self.image_search_request;
        self.image_searching = true;
        self.image_search_results.clear();
        cx.notify();
        let engine = self.engine.clone();
        cx.spawn(async move |this, cx| {
            let result =
                Promise::new(async move { engine.images().search(term, &registries).await })
                    .exec()
                    .await;
            let _ = this.update(cx, |this, cx| {
                if this.image_search_request != request_id {
                    return;
                }
                this.image_searching = false;
                match result {
                    Ok(items) => {
                        this.image_search_results = items;
                        cx.emit(ClientEvent::Refreshed);
                    }
                    Err(err) => cx.emit(ClientEvent::Error(err.to_string())),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn load_image_history(&mut self, id: String, cx: &mut Context<Self>) {
        let engine = self.engine.clone();
        cx.spawn(async move |this, cx| {
            let result = Promise::new(async move { engine.images().get(id).history().await })
                .exec()
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(items) => {
                        this.image_history = items;
                        cx.emit(ClientEvent::Refreshed);
                    }
                    Err(err) => cx.emit(ClientEvent::Error(err.to_string())),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn push_action(&mut self, description: impl Into<String>, cx: &mut Context<Self>) -> u64 {
        let id = self.next_action_id;
        self.next_action_id += 1;
        self.actions.insert(
            0,
            ActionItem {
                id,
                description: description.into(),
                state: ActionState::Ongoing,
                output: Vec::new(),
            },
        );
        cx.notify();
        id
    }

    fn append_action_output(&mut self, id: u64, line: String, cx: &mut Context<Self>) {
        if let Some(item) = self.actions.iter_mut().find(|a| a.id == id) {
            item.output.push(line);
            if item.output.len() > 200 {
                let excess = item.output.len() - 200;
                item.output.drain(..excess);
            }
            cx.notify();
        }
    }

    fn finish_action(
        &mut self,
        id: u64,
        state: ActionState,
        err_msg: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if let Some(item) = self.actions.iter_mut().find(|a| a.id == id) {
            item.state = state;
            if let Some(msg) = err_msg {
                item.output.push(msg);
            }
        }
        cx.notify();
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.refresh_with_completion(None, cx);
    }

    fn refresh_with_completion(
        &mut self,
        completed_resource: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let engine = self.engine.clone();
        let supports_pods = self.capabilities.pods;

        cx.spawn(async move |this, cx| {
            let res = Promise::new(async move {
                let info = engine.info().await.ok();
                let containers = engine.containers().list().await?;
                let images = engine.images().list().await?;
                let volumes = engine.volumes().list().await?;
                let pods = if supports_pods {
                    engine.pods().list().await.unwrap_or_default()
                } else {
                    Vec::new()
                };
                anyhow::Ok((info, containers, images, pods, volumes))
            })
            .exec()
            .await;

            let _ = this.update(cx, |this, cx| {
                match res {
                    Ok((info, containers, images, pods, volumes)) => {
                        this.info = info;
                        this.containers.replace(containers);
                        this.images.replace(images);
                        this.pods.replace(pods);
                        this.volumes.replace(volumes);
                        cx.emit(ClientEvent::Refreshed);
                    }
                    Err(err) => {
                        log::error!("Failed to refresh client data: {err}");
                        cx.emit(ClientEvent::Error(err.to_string()));
                    }
                }
                if let Some(key) = completed_resource {
                    this.pending_resources.remove(&key);
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn run_action<F, Fut>(&mut self, success_msg: impl Into<String>, cx: &mut Context<Self>, op: F)
    where
        F: FnOnce(Engine) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = anyhow::Result<()>> + Send + 'static,
    {
        let engine = self.engine.clone();
        let success_msg = success_msg.into();
        cx.spawn(async move |this, cx| {
            let res = Promise::new(async move { op(engine).await }).exec().await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(()) => {
                    cx.emit(ClientEvent::ActionSuccess(success_msg));
                    this.refresh(cx);
                }
                Err(err) => {
                    log::error!("Engine action failed: {err}");
                    cx.emit(ClientEvent::Error(err.to_string()));
                }
            });
        })
        .detach();
    }

    fn run_resource_action<F, Fut>(
        &mut self,
        key: String,
        action: ResourceAction,
        success_msg: impl Into<String>,
        cx: &mut Context<Self>,
        op: F,
    ) where
        F: FnOnce(Engine) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = anyhow::Result<()>> + Send + 'static,
    {
        if self.pending_resources.contains_key(&key) {
            return;
        }
        self.pending_resources.insert(key.clone(), action);
        cx.notify();
        let engine = self.engine.clone();
        let success_msg = success_msg.into();
        cx.spawn(async move |this, cx| {
            let res = Promise::new(async move { op(engine).await }).exec().await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(()) => {
                    cx.emit(ClientEvent::ActionSuccess(success_msg));
                    this.refresh_with_completion(Some(key), cx);
                }
                Err(err) => {
                    this.pending_resources.remove(&key);
                    log::error!("Engine resource action failed: {err}");
                    cx.emit(ClientEvent::Error(err.to_string()));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn create_container(
        &mut self,
        opts: opts::ContainerCreateOpts,
        start: bool,
        cx: &mut Context<Self>,
    ) {
        let name = opts.name.clone();
        let action_id = self.push_action(format!("Create container {name}"), cx);
        let engine = self.engine.clone();

        cx.spawn(async move |this, cx| {
            let res = Promise::new(async move {
                let id = engine.containers().create(opts).await?;
                if start {
                    engine.containers().get(id).start().await?;
                }
                anyhow::Ok(())
            })
            .exec()
            .await;

            let _ = this.update(cx, |this, cx| match res {
                Ok(()) => {
                    this.finish_action(action_id, ActionState::Finished, None, cx);
                    cx.emit(ClientEvent::ActionSuccess(format!(
                        "Created container {name}"
                    )));
                    this.refresh(cx);
                }
                Err(err) => {
                    this.finish_action(action_id, ActionState::Failed, Some(err.to_string()), cx);
                    cx.emit(ClientEvent::Error(err.to_string()));
                }
            });
        })
        .detach();
    }

    pub fn pull_image(&mut self, opts: opts::ImagePullOpts, cx: &mut Context<Self>) {
        let reference = opts.reference.clone();
        let action_id = self.push_action(format!("Pull image {reference}"), cx);
        let engine = self.engine.clone();

        cx.spawn(async move |this, cx| {
            let mut stream = Pipe::new(engine.images(), move |imgs| imgs.pull(opts)).stream();
            let mut failed: Option<String> = None;

            while let Some(item) = stream.next().await {
                match item {
                    Ok(dto::ImagePullReport::Streaming { line }) => {
                        let _ = this.update(cx, |this, cx| {
                            this.append_action_output(action_id, line, cx);
                        });
                    }
                    Ok(dto::ImagePullReport::Error { message }) => {
                        failed = Some(message);
                        break;
                    }
                    Ok(dto::ImagePullReport::Finished { .. }) => {}
                    Err(err) => {
                        failed = Some(err.to_string());
                        break;
                    }
                }
            }

            let _ = this.update(cx, |this, cx| {
                if let Some(err) = failed {
                    this.finish_action(action_id, ActionState::Failed, Some(err.clone()), cx);
                    cx.emit(ClientEvent::Error(err));
                } else {
                    this.finish_action(action_id, ActionState::Finished, None, cx);
                    cx.emit(ClientEvent::ActionSuccess(format!("Pulled {reference}")));
                    this.refresh(cx);
                }
            });
        })
        .detach();
    }

    pub fn build_image(&mut self, opts: opts::ImageBuildOpts, cx: &mut Context<Self>) {
        let tag = opts.tag.clone();
        let action_id = self.push_action(format!("Build image {tag}"), cx);
        let engine = self.engine.clone();

        cx.spawn(async move |this, cx| {
            let res = Promise::new(async move {
                let images = engine.images();
                let mut stream = images.build(opts)?;
                let mut collected = Vec::new();
                while let Some(item) = stream.next().await {
                    collected.push(item);
                }
                anyhow::Ok(collected)
            })
            .exec()
            .await;

            let _ = this.update(cx, |this, cx| match res {
                Ok(items) => {
                    let mut failed = None;
                    for item in items {
                        match item {
                            Ok(dto::ImageBuildReport::Streaming { line }) => {
                                this.append_action_output(action_id, line, cx);
                            }
                            Ok(dto::ImageBuildReport::Error { message }) => {
                                failed = Some(message);
                            }
                            Ok(dto::ImageBuildReport::Finished { .. }) => {}
                            Err(err) => {
                                failed = Some(err.to_string());
                            }
                        }
                    }
                    if let Some(err) = failed {
                        this.finish_action(action_id, ActionState::Failed, Some(err.clone()), cx);
                        cx.emit(ClientEvent::Error(err));
                    } else {
                        this.finish_action(action_id, ActionState::Finished, None, cx);
                        cx.emit(ClientEvent::ActionSuccess(format!("Built {tag}")));
                        this.refresh(cx);
                    }
                }
                Err(err) => {
                    this.finish_action(action_id, ActionState::Failed, Some(err.to_string()), cx);
                    cx.emit(ClientEvent::Error(err.to_string()));
                }
            });
        })
        .detach();
    }

    pub fn create_pod(&mut self, opts: opts::PodCreateOpts, cx: &mut Context<Self>) {
        let name = opts.name.clone();
        self.run_action(
            format!("Created pod {name}"),
            cx,
            move |engine| async move {
                engine.pods().create(opts).await?;
                Ok(())
            },
        );
    }

    pub fn create_volume(&mut self, opts: opts::VolumeCreateOpts, cx: &mut Context<Self>) {
        let name = opts.name.clone().unwrap_or_else(|| "volume".to_owned());
        self.run_action(
            format!("Created volume {name}"),
            cx,
            move |engine| async move {
                engine.volumes().create(opts).await?;
                Ok(())
            },
        );
    }

    pub fn rename_container(&mut self, id: String, name: String, cx: &mut Context<Self>) {
        self.run_action(
            format!("Renamed container to {name}"),
            cx,
            move |engine| async move { engine.containers().get(id).rename(&name).await },
        );
    }

    pub fn commit_container(
        &mut self,
        id: String,
        opts: opts::ContainerCommitOpts,
        cx: &mut Context<Self>,
    ) {
        let name = opts.repo.clone().unwrap_or_else(|| "image".to_owned());
        self.run_action(
            format!("Committed container as {name}"),
            cx,
            move |engine| async move { engine.containers().get(id).commit(opts).await },
        );
    }

    pub fn healthcheck_container(&mut self, id: String, cx: &mut Context<Self>) {
        self.run_action(
            "Container health check completed",
            cx,
            move |engine| async move { engine.containers().get(id).healthcheck().await },
        );
    }

    pub fn copy_from_container(
        &mut self,
        id: String,
        source: String,
        destination: String,
        cx: &mut Context<Self>,
    ) {
        self.run_action(
            format!("Copy {source} from container"),
            cx,
            move |engine| async move {
                let container = engine.containers().get(id);
                let mut stream = container.copy_from(source);
                let mut contents = Vec::new();
                while let Some(chunk) = stream.next().await {
                    contents.extend_from_slice(&chunk?);
                }
                tokio::fs::write(destination, contents).await?;
                Ok(())
            },
        );
    }

    pub fn copy_to_container(
        &mut self,
        id: String,
        source: String,
        destination: String,
        cx: &mut Context<Self>,
    ) {
        self.run_action(
            format!("Copy {source} to container"),
            cx,
            move |engine| async move {
                let contents = tokio::fs::read(source).await?;
                engine
                    .containers()
                    .get(id)
                    .copy_to(destination, contents)
                    .await
            },
        );
    }

    pub fn generate_kube_yaml(&mut self, id: String, pod: bool, cx: &mut Context<Self>) {
        let action_id = self.push_action("Generate Kubernetes YAML", cx);
        let engine = self.engine.clone();
        cx.spawn(async move |this, cx| {
            let result = Promise::new(async move {
                if pod {
                    engine.pods().get(id).generate_kube_yaml(false).await
                } else {
                    engine.containers().get(id).generate_kube_yaml(false).await
                }
            })
            .exec()
            .await;
            let _ = this.update(cx, |this, cx| match result {
                Ok(yaml) => {
                    for line in yaml.lines() {
                        this.append_action_output(action_id, line.to_owned(), cx);
                    }
                    this.finish_action(action_id, ActionState::Finished, None, cx);
                    cx.emit(ClientEvent::ActionSuccess(
                        "Kubernetes YAML generated".to_owned(),
                    ));
                }
                Err(err) => {
                    this.finish_action(action_id, ActionState::Failed, Some(err.to_string()), cx);
                    cx.emit(ClientEvent::Error(err.to_string()));
                }
            });
        })
        .detach();
    }

    pub fn tag_image(&mut self, id: String, repo: String, tag: String, cx: &mut Context<Self>) {
        self.run_action(
            format!("Tagged image {repo}:{tag}"),
            cx,
            move |engine| async move { engine.images().get(id).tag(repo, tag).await },
        );
    }

    pub fn untag_image(&mut self, id: String, repo: String, tag: String, cx: &mut Context<Self>) {
        self.run_action(
            format!("Removed image tag {repo}:{tag}"),
            cx,
            move |engine| async move { engine.images().get(id).untag(&repo, &tag).await },
        );
    }

    pub fn push_image(&mut self, id: String, repo: String, tag: String, cx: &mut Context<Self>) {
        let action_id = self.push_action(format!("Push image {repo}:{tag}"), cx);
        let engine = self.engine.clone();
        cx.spawn(async move |this, cx| {
            let images = engine.images();
            let image = images.get(id);
            let mut stream = image.push(opts::ImagePushOpts {
                repo: repo.clone(),
                tag: tag.clone(),
                tls_verify: true,
                ..Default::default()
            });
            let mut failure = None;
            while let Some(item) = stream.next().await {
                match item {
                    Ok(report) => {
                        if let Some(line) = report.stream {
                            let _ = this.update(cx, |this, cx| {
                                this.append_action_output(action_id, line, cx);
                            });
                        }
                        if let Some(error) = report.error {
                            failure = Some(error);
                            break;
                        }
                    }
                    Err(err) => {
                        failure = Some(err.to_string());
                        break;
                    }
                }
            }
            let _ = this.update(cx, |this, cx| match failure {
                Some(err) => {
                    this.finish_action(action_id, ActionState::Failed, Some(err.clone()), cx);
                    cx.emit(ClientEvent::Error(err));
                }
                None => {
                    this.finish_action(action_id, ActionState::Finished, None, cx);
                    cx.emit(ClientEvent::ActionSuccess(format!("Pushed {repo}:{tag}")));
                }
            });
        })
        .detach();
    }

    pub fn prune_containers(&mut self, opts: opts::ContainersPruneOpts, cx: &mut Context<Self>) {
        self.run_action("Pruned containers", cx, move |engine| async move {
            engine.containers().prune(opts).await?;
            Ok(())
        });
    }

    pub fn prune_pods(&mut self, cx: &mut Context<Self>) {
        self.run_action("Pruned pods", cx, move |engine| async move {
            engine.pods().prune().await?;
            Ok(())
        });
    }

    pub fn prune_images(&mut self, opts: opts::ImagesPruneOpts, cx: &mut Context<Self>) {
        self.run_action("Pruned images", cx, move |engine| async move {
            engine.images().prune(opts).await?;
            Ok(())
        });
    }

    pub fn prune_volumes(&mut self, opts: opts::VolumesPruneOpts, cx: &mut Context<Self>) {
        self.run_action("Pruned volumes", cx, move |engine| async move {
            engine.volumes().prune(opts).await?;
            Ok(())
        });
    }

    pub fn start_container(&mut self, id: String, cx: &mut Context<Self>) {
        let key = format!("container:{id}");
        self.run_resource_action(
            key,
            ResourceAction::Start,
            "Container started",
            cx,
            move |engine| async move { engine.containers().get(id).start().await },
        );
    }

    pub fn stop_container(&mut self, id: String, cx: &mut Context<Self>) {
        let key = format!("container:{id}");
        self.run_resource_action(
            key,
            ResourceAction::Stop,
            "Container stopped",
            cx,
            move |engine| async move { engine.containers().get(id).stop().await },
        );
    }

    pub fn restart_container(&mut self, id: String, cx: &mut Context<Self>) {
        let key = format!("container:{id}");
        self.run_resource_action(
            key,
            ResourceAction::Restart,
            "Container restarted",
            cx,
            move |engine| async move { engine.containers().get(id).restart(false).await },
        );
    }

    pub fn pause_container(&mut self, id: String, cx: &mut Context<Self>) {
        let key = format!("container:{id}");
        self.run_resource_action(
            key,
            ResourceAction::Pause,
            "Container paused",
            cx,
            move |engine| async move { engine.containers().get(id).pause().await },
        );
    }

    pub fn unpause_container(&mut self, id: String, cx: &mut Context<Self>) {
        let key = format!("container:{id}");
        self.run_resource_action(
            key,
            ResourceAction::Resume,
            "Container resumed",
            cx,
            move |engine| async move { engine.containers().get(id).unpause().await },
        );
    }

    pub fn delete_container(&mut self, id: String, force: bool, cx: &mut Context<Self>) {
        self.run_action("Container deleted", cx, move |engine| async move {
            engine.containers().get(id).remove(force).await
        });
    }

    pub fn start_pod(&mut self, id: String, cx: &mut Context<Self>) {
        let key = format!("pod:{id}");
        self.run_resource_action(
            key,
            ResourceAction::Start,
            "Pod started",
            cx,
            move |engine| async move { engine.pods().get(id).start().await },
        );
    }

    pub fn restart_pod(&mut self, id: String, cx: &mut Context<Self>) {
        let key = format!("pod:{id}");
        self.run_resource_action(
            key,
            ResourceAction::Restart,
            "Pod restarted",
            cx,
            move |engine| async move { engine.pods().get(id).restart(false).await },
        );
    }

    pub fn stop_pod(&mut self, id: String, cx: &mut Context<Self>) {
        let key = format!("pod:{id}");
        self.run_resource_action(
            key,
            ResourceAction::Stop,
            "Pod stopped",
            cx,
            move |engine| async move { engine.pods().get(id).stop(false).await },
        );
    }

    pub fn pause_pod(&mut self, id: String, cx: &mut Context<Self>) {
        let key = format!("pod:{id}");
        self.run_resource_action(
            key,
            ResourceAction::Pause,
            "Pod paused",
            cx,
            move |engine| async move { engine.pods().get(id).pause().await },
        );
    }

    pub fn unpause_pod(&mut self, id: String, cx: &mut Context<Self>) {
        let key = format!("pod:{id}");
        self.run_resource_action(
            key,
            ResourceAction::Resume,
            "Pod resumed",
            cx,
            move |engine| async move { engine.pods().get(id).unpause().await },
        );
    }

    pub fn delete_pod(&mut self, id: String, force: bool, cx: &mut Context<Self>) {
        self.run_action("Pod deleted", cx, move |engine| async move {
            engine.pods().get(id).remove(force).await
        });
    }

    pub fn delete_image(&mut self, id: String, force: bool, cx: &mut Context<Self>) {
        self.run_action("Image deleted", cx, move |engine| async move {
            engine.images().get(id).remove(force).await
        });
    }

    pub fn delete_volume(&mut self, name: String, force: bool, cx: &mut Context<Self>) {
        self.run_action("Volume deleted", cx, move |engine| async move {
            engine.volumes().get(name).remove(force).await
        });
    }

    pub async fn fetch_container_top(
        engine: Engine,
        id: String,
    ) -> anyhow::Result<Option<dto::Top>> {
        Promise::new(async move {
            let api = engine.containers().get(id);
            let mut stream = api.top_stream(1);
            match stream.next().await {
                Some(Ok(top)) => Ok(Some(top)),
                Some(Err(err)) => Err(err),
                None => Ok(None),
            }
        })
        .exec()
        .await
    }

    pub async fn fetch_container_stats(
        engine: Engine,
        id: String,
    ) -> anyhow::Result<Option<dto::ContainerStats>> {
        Promise::new(async move {
            let containers = engine.containers();
            let mut stream = containers.stats_stream(1);
            match stream.next().await {
                Some(Ok(all)) => Ok(all
                    .into_single_stats()
                    .into_iter()
                    .find(|(cid, _)| cid == &id)
                    .map(|(_, stats)| stats)),
                Some(Err(err)) => Err(err),
                None => Ok(None),
            }
        })
        .exec()
        .await
    }

    pub async fn fetch_all_container_stats(
        engine: Engine,
    ) -> anyhow::Result<Vec<(String, dto::ContainerStats)>> {
        Promise::new(async move {
            let containers = engine.containers();
            let mut stream = containers.stats_stream(1);
            // Docker needs two samples to calculate CPU usage. Keep the second
            // sample, which also works for engines that report CPU directly.
            let _ = stream
                .next()
                .await
                .transpose()?
                .ok_or_else(|| anyhow::anyhow!("No container stats available"))?;
            stream
                .next()
                .await
                .transpose()?
                .map(dto::AllContainerStats::into_single_stats)
                .ok_or_else(|| anyhow::anyhow!("Container stats stream ended"))
        })
        .exec()
        .await
    }
}
