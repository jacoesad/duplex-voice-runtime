use duplex_voice_runtime::{DeterministicDialogEngine, SessionActor, SessionId};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (session, mut delivery, task) =
        SessionActor::spawn(SessionId::new(1), DeterministicDialogEngine::default());

    session.submit_text("hello").await?;
    let candidate = delivery.next_candidate().await?;
    delivery.confirm(candidate.identity()).await?;
    println!("{}", candidate.assistant_text());

    session.shutdown().await?;
    task.wait().await?;
    Ok(())
}
