use std::sync::OnceLock;

use futures::Stream;
use futures::StreamExt;
use futures::stream::BoxStream;

pub fn runtime() -> &'static tokio::runtime::Runtime {
    static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| tokio::runtime::Runtime::new().expect("Failed to create tokio runtime"))
}

pub struct Promise<Fut>(Fut);

impl<Fut> Promise<Fut> {
    pub fn new(future: Fut) -> Self {
        Self(future)
    }
}

impl<Fut> Promise<Fut>
where
    Fut: Future,
{
    pub fn block_on(self) -> Fut::Output {
        runtime().block_on(self.0)
    }
}

impl<Fut> Promise<Fut>
where
    Fut: Future + Send + 'static,
    Fut::Output: Send + 'static,
{
    pub fn spawn(self) -> tokio::task::JoinHandle<Fut::Output> {
        runtime().spawn(self.0)
    }

    pub async fn exec(self) -> Fut::Output {
        self.spawn().await.expect("Failed to spawn future")
    }
}

pub struct Pipe<A, P> {
    api: A,
    producer: P,
}

impl<A, P, I> Pipe<A, P>
where
    A: Send + 'static,
    for<'r> P: FnOnce(&'r A) -> BoxStream<'r, I> + Send + 'static,
    I: Send + 'static,
{
    pub fn new(api: A, producer: P) -> Self {
        Self { api, producer }
    }

    pub fn stream(self) -> impl Stream<Item = I> {
        let (tx, rx) = tokio::sync::mpsc::channel(10);

        Promise::new(async move {
            let mut stream = (self.producer)(&self.api);

            while let Some(item) = stream.next().await {
                if tx.send(item).await.is_err() {
                    break;
                }
            }
        })
        .spawn();

        tokio_stream::wrappers::ReceiverStream::new(rx)
    }
}
