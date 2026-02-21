
use std::time::Duration;

use anyhow::Result;
use tokio::try_join;
use zeroconf_tokio::{MdnsService, MdnsServiceAsync, ServiceType, prelude::TMdnsService};

async fn register_services() -> Result<()> {
    println!("Starting MDNS service");

    let svct = ServiceType::new("_https", "_tcp")?;
    let mut svc = MdnsService::new(svct, 443);
    svc.set_host("www.example.com");
    println!("Adding MDNS service {svc:?}");

    let mut asvc = MdnsServiceAsync::new(svc)?;

    let _result = asvc.start().await?;

    Ok(())
}

async fn sleep_forever() -> Result<()> {
    tokio::time::sleep(Duration::from_secs(u64::MAX)).await;
    Ok(())
}

#[allow(unreachable_code)]
async fn print_loop() -> Result<()> {
    println!("Starting print loop");
    loop {
        println!("Print Loop Is Alive!");
        tokio::time::sleep(Duration::from_secs(1)).await;
    }

    Ok(())
}


fn main() -> Result<()> {

    println!("Starting Tokio runtime");
    let trt = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;

    trt.block_on(
        async {
            try_join!(
                register_services(),
                print_loop(),
            )
        }
    )?;

    Ok(())
}
