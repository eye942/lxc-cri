use std::collections::HashMap;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status};

pub mod cri_api {
    tonic::include_proto!("runtime.v1");
}

#[derive(Default, Debug)]
pub struct Runtime;

use cri_api::runtime_service_server::RuntimeService;
pub use cri_api::runtime_service_server::RuntimeServiceServer;

use crate::lib_lxc;

#[tonic::async_trait]
impl RuntimeService for Runtime {
    async fn version(
        &self,
        request: Request<cri_api::VersionRequest>,
    ) -> Result<Response<cri_api::VersionResponse>, Status> {
        println!("Received VersionRequest: {:?}", request);
        let response = cri_api::VersionResponse {
            version: env!("CARGO_PKG_VERSION"),
            runtime_name: "lxc",
            runtime_version: lib_cri::get_runtime_version(),
            runtime_api_version: "v1alpha2".to_string(),
        };
        Ok(Response::new(response))
    }

    async fn run_pod_sandbox(
        &self,
        request: Request<cri_api::RunPodSandboxRequest>,
    ) -> Result<Response<cri_api::RunPodSandboxResponse>, Status> {
        println!("Received RunPodSandboxRequest: {:?}", request);
        lib_cri::
        let response = cri_api::RunPodSandboxResponse {
            pod_sandbox_id: "sandbox-id".to_string(),
        };
        Ok(Response::new(response))
    }

    async fn stop_pod_sandbox(
        &self,
        request: Request<cri_api::StopPodSandboxRequest>,
    ) -> Result<Response<cri_api::StopPodSandboxResponse>, Status> {
        println!("Received StopPodSandboxRequest: {:?}", request);
        let response = cri_api::StopPodSandboxResponse {};
        Ok(Response::new(response))
    }

    async fn remove_pod_sandbox(
        &self,
        request: Request<cri_api::RemovePodSandboxRequest>,
    ) -> Result<Response<cri_api::RemovePodSandboxResponse>, Status> {
        println!("Received RemovePodSandboxRequest: {:?}", request);
        let response = cri_api::RemovePodSandboxResponse {};
        Ok(Response::new(response))
    }

    async fn pod_sandbox_status(
        &self,
        request: Request<cri_api::PodSandboxStatusRequest>,
    ) -> Result<Response<cri_api::PodSandboxStatusResponse>, Status> {
        unimplemented!();
        println!("Received PodSandboxStatusRequest: {:?}", request);
        // let response = cri_api::PodSandboxStatusResponse {
        //     status: Some(cri_api::PodSandboxStatus {
        //         id: "sandbox-id".to_string(),
        //         state: cri_api::PodSandboxState::Ready as i32,
        //         // Add other fields as necessary
        //     }),
        // };
        // Ok(Response::new(response))
    }

    async fn list_pod_sandbox(
        &self,
        request: Request<cri_api::ListPodSandboxRequest>,
    ) -> Result<Response<cri_api::ListPodSandboxResponse>, Status> {
        unimplemented!()
        // println!("Received ListPodSandboxRequest: {:?}", request);
        // let response = cri_api::ListPodSandboxResponse {
        //     items: vec![cri_api::PodSandbox {
        //         id: "sandbox-id".to_string(),
        //         state: cri_api::PodSandboxState::Ready as i32,
        //         // Add other fields as necessary
        //     }],
        // };
        // Ok(Response::new(response))
    }

    async fn create_container(
        &self,
        request: Request<cri_api::CreateContainerRequest>,
    ) -> Result<Response<cri_api::CreateContainerResponse>, Status> {
        println!("Received CreateContainerRequest: {:?}", request);
        let response = cri_api::CreateContainerResponse {
            container_id: "container-id".to_string(),
        };
        Ok(Response::new(response))
    }

    async fn start_container(
        &self,
        request: Request<cri_api::StartContainerRequest>,
    ) -> Result<Response<cri_api::StartContainerResponse>, Status> {
        println!("Received StartContainerRequest: {:?}", request);
        let response = cri_api::StartContainerResponse {};
        Ok(Response::new(response))
    }

    async fn stop_container(
        &self,
        request: Request<cri_api::StopContainerRequest>,
    ) -> Result<Response<cri_api::StopContainerResponse>, Status> {
        println!("Received StopContainerRequest: {:?}", request);
        let response = cri_api::StopContainerResponse {};
        Ok(Response::new(response))
    }

    async fn remove_container(
        &self,
        request: Request<cri_api::RemoveContainerRequest>,
    ) -> Result<Response<cri_api::RemoveContainerResponse>, Status> {
        println!("Received RemoveContainerRequest: {:?}", request);
        let response = cri_api::RemoveContainerResponse {};
        Ok(Response::new(response))
    }

    async fn list_containers(
        &self,
        request: Request<cri_api::ListContainersRequest>,
    ) -> Result<Response<cri_api::ListContainersResponse>, Status> {
        unimplemented!()
        // println!("Received ListContainersRequest: {:?}", request);
        // let response = cri_api::ListContainersResponse {
        //     containers: vec![cri_api::Container {
        //         id: "container-id".to_string(),
        //         state: cri_api::ContainerState::Running as i32,
        //         // Add other fields as necessary
        //     }],
        // };
        // Ok(Response::new(response))
    }

    async fn container_status(
        &self,
        request: Request<cri_api::ContainerStatusRequest>,
    ) -> Result<Response<cri_api::ContainerStatusResponse>, Status> {
        unimplemented!()
        // println!("Received ContainerStatusRequest: {:?}", request);
        // let response = cri_api::ContainerStatusResponse {
        //     status: Some(cri_api::ContainerStatus {
        //         id: "container-id".to_string(),
        //         state: cri_api::ContainerState::Running as i32,
        //         // Add other fields as necessary
        //     }),
        // };
        // Ok(Response::new(response))
    }

    async fn update_container_resources(
        &self,
        request: Request<cri_api::UpdateContainerResourcesRequest>,
    ) -> Result<Response<cri_api::UpdateContainerResourcesResponse>, Status> {
        println!("Received UpdateContainerResourcesRequest: {:?}", request);
        let response = cri_api::UpdateContainerResourcesResponse {};
        Ok(Response::new(response))
    }

    async fn reopen_container_log(
        &self,
        request: Request<cri_api::ReopenContainerLogRequest>,
    ) -> Result<Response<cri_api::ReopenContainerLogResponse>, Status> {
        println!("Received ReopenContainerLogRequest: {:?}", request);
        let response = cri_api::ReopenContainerLogResponse {};
        Ok(Response::new(response))
    }

    async fn exec_sync(
        &self,
        request: Request<cri_api::ExecSyncRequest>,
    ) -> Result<Response<cri_api::ExecSyncResponse>, Status> {
        println!("Received ExecSyncRequest: {:?}", request);
        let response = cri_api::ExecSyncResponse {
            exit_code: 0,
            stdout: "output".to_string().into_bytes(),
            stderr: "error".to_string().into_bytes(),
        };
        Ok(Response::new(response))
    }

    async fn exec(
        &self,
        request: Request<cri_api::ExecRequest>,
    ) -> Result<Response<cri_api::ExecResponse>, Status> {
        unimplemented!()
        // println!("Received ExecRequest: {:?}", request);
        // let (tx, rx) = mpsc::channel(4);

        // // Simulate sending some data
        // tokio::spawn(async move {
        //     tx.send(cri_api::ExecResponse {
        //         data: "exec data".to_string(),
        //     })
        //     .await
        //     .unwrap();
        // });

        // Ok(Response::new(ReceiverStream::new(rx)))
    }

    async fn attach(
        &self,
        request: Request<cri_api::AttachRequest>,
    ) -> Result<Response<cri_api::AttachResponse>, Status> {
        unimplemented!();
        // println!("Received PortForwardRequest: {:?}", request);
        // let (tx, rx) = mpsc::channel(4);

        // // Simulate sending some data
        // tokio::spawn(async move {
        //     tx.send(cri_api::PortForwardResponse { port: 8080 })
        //         .await
        //         .unwrap();
        // });

        // Ok(Response::new(ReceiverStream::new(rx)))
    }

    async fn port_forward(
        &self,
        request: Request<cri_api::PortForwardRequest>,
    ) -> Result<Response<cri_api::PortForwardResponse>, Status> {
        unimplemented!();
        // println!("Received PortForwardRequest: {:?}", request);
        // let (tx, rx) = mpsc::channel(4);

        // // Simulate sending some data
        // tokio::spawn(async move {
        //     tx.send(cri_api::PortForwardResponse { port: 8080 })
        //         .await
        //         .unwrap();
        // });

        // Ok(Response::new(ReceiverStream::new(rx)))
    }

    async fn container_stats(
        &self,
        request: Request<cri_api::ContainerStatsRequest>,
    ) -> Result<Response<cri_api::ContainerStatsResponse>, Status> {
        unimplemented!()
        // println!("Received ContainerStatsRequest: {:?}", request);
        // let (tx, rx) = mpsc::channel(4);

        // // Simulate sending some stats data
        // tokio::spawn(async move {
        //     tx.send(cri_api::ContainerStatsResponse {
        //         stats: Some(cri_api::ContainerStats {
        //             cpu_usage: 1000,
        //             memory_usage: 2048,
        //             // Add other fields as necessary
        //         }),
        //     })
        //     .await
        //     .unwrap();
        // });

        // Ok(Response::new(ReceiverStream::new(rx)))
    }

    async fn list_container_stats(
        &self,
        request: Request<cri_api::ListContainerStatsRequest>,
    ) -> Result<Response<cri_api::ListContainerStatsResponse>, Status> {
        println!("Received ListContainerStatsRequest: {:?}", request);
        unimplemented!();
        // let response = cri_api::ListContainerStatsResponse {
        //     stats: vec![cri_api::ContainerStats {
        //         cpu_usage: 1000,
        //         memory_usage: 2048,
        //         // Add other fields as necessary
        //     }],
        // };
        // Ok(Response::new(response))
    }

    async fn pod_sandbox_stats(
        &self,
        request: Request<cri_api::PodSandboxStatsRequest>,
    ) -> Result<Response<cri_api::PodSandboxStatsResponse>, Status> {
        println!("Received PodSandboxStatsRequest: {:?}", request);
        // let (tx, rx) = mpsc::channel(4);

        // Simulate sending some stats data
        // tokio::spawn(async move {
        //     tx.send(cri_api::PodSandboxStatsResponse {
        //         stats: Some(cri_api::PodSandboxStats {
        //             cpu_usage: 1000,
        //             memory_usage: 2048,
        //             // Add other fields as necessary
        //         }),
        //     })
        //     .await
        //     .unwrap();
        // });

        // Ok(Response::new(ReceiverStream::new(rx)))
        unimplemented!()
    }

    async fn list_pod_sandbox_stats(
        &self,
        request: Request<cri_api::ListPodSandboxStatsRequest>,
    ) -> Result<Response<cri_api::ListPodSandboxStatsResponse>, Status> {
        println!("Received ListPodSandboxStatsRequest: {:?}", request);
        // let response = cri_api::ListPodSandboxStatsResponse {
        //     stats: vec![cri_api::PodSandboxStats {
        //         cpu_usage: 1000,
        //         memory_usage: 2048,
        //         // Add other fields as necessary
        //     }],
        // };
        // Ok(Response::new(response))
        unimplemented!()
    }

    async fn update_runtime_config(
        &self,
        request: Request<cri_api::UpdateRuntimeConfigRequest>,
    ) -> Result<Response<cri_api::UpdateRuntimeConfigResponse>, Status> {
        println!("Received UpdateRuntimeConfigRequest: {:?}", request);
        let response = cri_api::UpdateRuntimeConfigResponse {};
        Ok(Response::new(response))
    }

    async fn status(
        &self,
        request: Request<cri_api::StatusRequest>,
    ) -> Result<Response<cri_api::StatusResponse>, Status> {
        println!("Received StatusRequest: {:?}", request);
        // let response = cri_api::StatusResponse {
        //     status: cri_api::RuntimeStatus::Ready as i32,
        //     message: "Runtime is ready".to_string(),
        // };
        // Ok(Response::new(response))
        unimplemented!()
    }

    async fn checkpoint_container(
        &self,
        request: Request<cri_api::CheckpointContainerRequest>,
    ) -> Result<Response<cri_api::CheckpointContainerResponse>, Status> {
        println!("Received CheckpointContainerRequest: {:?}", request);
        let response = cri_api::CheckpointContainerResponse {};
        Ok(Response::new(response))
    }

    type GetContainerEventsStream = ReceiverStream<tonic::Result<cri_api::ContainerEventResponse>>;
    async fn get_container_events(
        &self,
        request: Request<cri_api::GetEventsRequest>,
    ) -> Result<Response<Self::GetContainerEventsStream>, Status> {
        println!("Received GetContainerEventsRequest: {:?}", request);
        let (tx, rx) = mpsc::channel(4);

        // Simulate sending some container events
        tokio::spawn(async move {
            tx.send(Ok(cri_api::ContainerEventResponse {
                container_id: "container-id".to_string(),
                container_event_type: cri_api::ContainerEventType::ContainerCreatedEvent as i32,
                created_at: 1622547800,
                pod_sandbox_status: Some(cri_api::PodSandboxStatus {
                    id: "sandbox-id".to_string(),
                    metadata: Some(cri_api::PodSandboxMetadata {
                        name: "example-pod".to_string(),
                        namespace: "default".to_string(),
                        uid: "pod-uid".to_string(),
                        attempt: 1,
                    }),
                    labels: HashMap::from([
                        ("key".to_string(), "example-label".to_string()),
                        ("value".to_string(), "label-value".to_string()),
                    ]),
                    state: cri_api::PodSandboxState::SandboxReady as i32,
                    created_at: 1622547800,
                    network: Some(cri_api::PodSandboxNetworkStatus {
                        ip: "123.123.123.123".to_string(),
                        additional_ips: vec![],
                    }),
                    ..Default::default()
                }),
                containers_statuses: vec![cri_api::ContainerStatus {
                    id: "container-id".to_string(),
                    state: cri_api::ContainerState::ContainerRunning as i32,
                    ..Default::default() // Add other fields as necessary
                }],
            }))
            .await
            .unwrap();
        });

        Ok(Response::new(ReceiverStream::new(rx)))
    }

    async fn list_metric_descriptors(
        &self,
        request: Request<cri_api::ListMetricDescriptorsRequest>,
    ) -> Result<Response<cri_api::ListMetricDescriptorsResponse>, Status> {
        println!("Received ListMetricDescriptorsRequest: {:?}", request);
        let response = cri_api::ListMetricDescriptorsResponse {
            descriptors: vec![cri_api::MetricDescriptor {
                name: "cpu_usage_ns".to_string(),
                help: "CPU usage in nanoseconds".to_string(),
                label_keys: vec!["container_id".to_string(), "pod_sandbox_id".to_string()],
            }],
        };
        Ok(Response::new(response))
    }

    async fn list_pod_sandbox_metrics(
        &self,
        request: Request<cri_api::ListPodSandboxMetricsRequest>,
    ) -> Result<Response<cri_api::ListPodSandboxMetricsResponse>, Status> {
        println!("Received ListPodSandboxMetricsRequest: {:?}", request);
        let response = cri_api::ListPodSandboxMetricsResponse {
            pod_metrics: vec![cri_api::PodSandboxMetrics {
                pod_sandbox_id: "sandbox-id".to_string(),
                ..Default::default()
            }],
        };
        Ok(Response::new(response))
    }

    async fn runtime_config(
        &self,
        request: Request<cri_api::RuntimeConfigRequest>,
    ) -> Result<Response<cri_api::RuntimeConfigResponse>, Status> {
        println!("Received RuntimeConfigRequest: {:?}", request);
        let response = cri_api::RuntimeConfigResponse {
            linux: Some(cri_api::LinuxRuntimeConfiguration {
                ..Default::default()
            }),
        };
        Ok(Response::new(response))
    }

    async fn update_pod_sandbox_resources(
        &self,
        request: Request<cri_api::UpdatePodSandboxResourcesRequest>,
    ) -> Result<Response<cri_api::UpdatePodSandboxResourcesResponse>, Status> {
        println!("Received UpdatePodSandboxResourcesRequest: {:?}", request);
        let response = cri_api::UpdatePodSandboxResourcesResponse {};
        Ok(Response::new(response))
    }
}
