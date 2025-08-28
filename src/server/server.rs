mod image_service;
mod runtime_service;

use image_service::{Image, ImageServiceServer};
use runtime_service::{Runtime, RuntimeServiceServer};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse().unwrap();
    let runtime = Runtime;
    let images = Image;

    println!("Server listening on {}", addr);

    tonic::transport::Server::builder()
        .add_service(RuntimeServiceServer::new(runtime))
        .add_service(ImageServiceServer::new(images))
        .serve(addr)
        .await?;
    Ok(())
}
