use std::time::Instant;

use laravel::console::{Console, command};

/// Prepare a fresh database and serve: the start command of the hosted demo. The database lives on the instance's
/// disk, so it is built again whenever an instance starts, also after waking from scale to zero.
#[command("demo:start")]
async fn start(console: &mut Console) -> laravel::Result<u8> {
    let started = Instant::now();
    crate::demo::prepare_database().await?;
    console.info(format!(
        "Database ready in {} ms, serving.",
        started.elapsed().as_millis()
    ));

    serve()
}

/// Replaces this process with `serve`, so the server gets the signals of the platform directly.
#[cfg(unix)]
fn serve() -> laravel::Result<u8> {
    use std::os::unix::process::CommandExt;

    let error = std::process::Command::new(std::env::current_exe()?).arg("serve").exec();

    Err(error.into())
}

#[cfg(not(unix))]
fn serve() -> laravel::Result<u8> {
    let status = std::process::Command::new(std::env::current_exe()?)
        .arg("serve")
        .status()?;

    Ok(u8::try_from(status.code().unwrap_or(1)).unwrap_or(1))
}
