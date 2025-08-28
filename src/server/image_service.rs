use std::collections::HashMap;

use tonic::{Request, Response, Status};

pub mod cri_api {
    tonic::include_proto!("runtime.v1");
}

#[derive(Debug, Default)]
pub struct Image;

use cri_api::image_service_server::ImageService;
pub use cri_api::image_service_server::ImageServiceServer;

#[tonic::async_trait]
impl ImageService for Image {
    async fn list_images(
        &self,
        _request: Request<cri_api::ListImagesRequest>,
    ) -> Result<Response<cri_api::ListImagesResponse>, Status> {
        // Here you would implement the logic to list images
        let response = cri_api::ListImagesResponse {
            images: vec![], // Placeholder for actual image data
        };
        Ok(Response::new(response))
    }

    async fn image_status(
        &self,
        _request: Request<cri_api::ImageStatusRequest>,
    ) -> Result<Response<cri_api::ImageStatusResponse>, Status> {
        // Here you would implement the logic to get the status of an image
        let response = cri_api::ImageStatusResponse {
            image: None, // Placeholder for actual image status
            info: HashMap::from([("status".to_string(), "Image status info".to_string())]),
        };
        Ok(Response::new(response))
    }

    async fn pull_image(
        &self,
        _request: Request<cri_api::PullImageRequest>,
    ) -> Result<Response<cri_api::PullImageResponse>, Status> {
        // Here you would implement the logic to pull an image
        let response = cri_api::PullImageResponse {
            image_ref: "example/image:latest".to_string(), // Placeholder for actual image reference
        };
        Ok(Response::new(response))
    }

    async fn remove_image(
        &self,
        _request: Request<cri_api::RemoveImageRequest>,
    ) -> Result<Response<cri_api::RemoveImageResponse>, Status> {
        // Here you would implement the logic to remove an image
        let response = cri_api::RemoveImageResponse {};
        Ok(Response::new(response))
    }

    async fn image_fs_info(
        &self,
        _request: Request<cri_api::ImageFsInfoRequest>,
    ) -> Result<Response<cri_api::ImageFsInfoResponse>, Status> {
        // Here you would implement the logic to get image filesystem info
        let response = cri_api::ImageFsInfoResponse {
            image_filesystems: vec![],     // Placeholder for actual filesystem info
            container_filesystems: vec![], // Placeholder for actual filesystem info
        };
        Ok(Response::new(response))
    }
}
