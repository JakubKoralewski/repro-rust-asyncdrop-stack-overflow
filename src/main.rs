#![feature(async_drop)]

#[derive(Debug)]
struct Dropped;


// async drop doesn't even have to be implemented
// impl Drop for Dropped {
//     fn drop(&mut self) {}
// }

// impl std::future::AsyncDrop for Dropped {
//     async fn drop(self: std::pin::Pin<&mut Dropped>) {}
// }

#[tracing::instrument(level="trace")]
async fn foo(a: i32, b: Vec<u32>, c: std::time::SystemTime) {
    let mut x = [ 0; 30 * 1024];
    x[54] = 1;
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    println!("{}", x.iter().sum::<i32>());
}

fn main() -> Result<(), snafu::Whatever> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("Failed to create Tokio runtime");
    let future = async {
        let d = Dropped;
        let mut futures = vec![];

        for i in 0..20 {
            let f = foo(i, (20..500).collect(), std::time::SystemTime::now()).await;
            futures.push(f);
        }
        let x = [0; 400 * 1024];

        tokio::time::sleep(std::time::Duration::from_millis(100)).await;


        println!("{d:?} {}", x.iter().sum::<i32>());
    };
    let size= std::mem::size_of_val(&future);
    println!("{} ({} KB)", size, size / 1024);

    rt.block_on(future);

    Ok(())
}
