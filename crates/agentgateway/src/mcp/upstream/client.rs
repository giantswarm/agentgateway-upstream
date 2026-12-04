use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use crate::client::ResolvedDestination;
use crate::proxy::ProxyError;
use crate::proxy::httpproxy::PolicyClient;
use crate::store::BackendPolicies;
use crate::telemetry::metrics::{OutboundCallKind, OutboundCallSubtype};
use crate::types::agent::SimpleBackend;

/// HTTP client for MCP upstream backends with optional stateful session affinity.
/// Used by all HTTP-based MCP upstream transports (SSE, StreamableHTTP, OpenAPI).
///
/// When `stateful` is true, this client captures the resolved backend address
/// from the first response and pins all subsequent requests to that same endpoint.
/// This ensures session affinity for stateful MCP backends with multiple replicas.
/// The pin lasts as long as its endpoint: once the endpoint leaves the service, or a dial
/// to it fails, the pin is dropped and the next request resolves the backend afresh.
#[derive(Debug, Clone)]
pub(crate) struct McpHttpClient {
	client: PolicyClient,
	backend: Arc<SimpleBackend>,
	base_policies: BackendPolicies,
	pinned_dest: Arc<Mutex<Option<ResolvedDestination>>>,
	stateful: bool,
	target_name: String,
}

impl McpHttpClient {
	pub fn new(
		client: PolicyClient,
		backend: SimpleBackend,
		policies: BackendPolicies,
		stateful: bool,
		target_name: String,
	) -> Self {
		Self {
			client,
			backend: Arc::new(backend),
			base_policies: policies,
			pinned_dest: Arc::new(Mutex::new(None)),
			stateful,
			target_name,
		}
	}

	pub async fn call(
		&self,
		req: crate::http::Request,
	) -> Result<http::Response<crate::http::Body>, ProxyError> {
		let client = self.client.with_parent(&req);
		let mut policies = self.base_policies.clone();

		let pinned = if self.stateful && policies.override_dest.is_none() {
			self.live_pin()
		} else {
			None
		};
		if let Some(pinned) = pinned {
			tracing::trace!(
				target = %self.target_name,
				backend = %self.backend,
				endpoint = %pinned,
				"using pinned backend endpoint"
			);
			policies.override_dest = Some(pinned);
		}

		let resp = Box::pin(
			client
				.with_outbound(OutboundCallKind::Primary, OutboundCallSubtype::Mcp)
				.with_dtrace_scope(format!("mcp {}", self.target_name))
				// The Upstream layer owns the semantic MCP span so it can include the MCP method,
				// target, and tool name. Tracing this HTTP transport would create a duplicate span.
				.call_with_explicit_policies_untraced(req, &self.backend, policies),
		)
		.await;
		let resp = match resp {
			Err(err) if pinned.is_some() && is_dial_failure(&err) => {
				// The pinned endpoint is unreachable: the next request resolves the backend afresh.
				self.unpin(pinned, &err);
				return Err(err);
			},
			resp => resp?,
		};

		// Capture resolved destination on first request if stateful
		if self.stateful
			&& self.pinned_dest.lock().unwrap().is_none()
		// Only pin to services. Pinning to a specific IP for DNS resolution is not appropriate.
		// With Service, we know there are replicas of the pod and we can pin to that.
		&& let SimpleBackend::Service(_, _) = &*self.backend
			&& let Some(resolved) = resp.extensions().get::<ResolvedDestination>()
		{
			self.pin_backend(*resolved);
		}

		Ok(resp)
	}

	pub fn pin_backend(&self, resolved: ResolvedDestination) {
		tracing::debug!(
			target = %self.target_name,
			backend = %self.backend,
			endpoint = %resolved.0,
			"pinned stateful MCP session to backend endpoint"
		);
		*self.pinned_dest.lock().unwrap() = Some(resolved);
	}

	/// Returns the pinned endpoint while the backend still has it; drops a pin whose endpoint has
	/// left the service, so the request is balanced across the live endpoints instead.
	fn live_pin(&self) -> Option<SocketAddr> {
		let pinned = self.pinned_backend()?;
		if let SimpleBackend::Service(svc, _) = &*self.backend {
			let discovery = self.client.inputs.stores.read_discovery();
			if !svc.endpoints.has_override(&discovery.workloads, pinned) {
				drop(discovery);
				self.unpin(Some(pinned), "endpoint is no longer part of the service");
				return None;
			}
		}
		Some(pinned)
	}

	/// Drops the pin if it is still `pinned`; a pin a concurrent request set since is kept.
	fn unpin(&self, pinned: Option<SocketAddr>, reason: impl std::fmt::Display) {
		let mut current = self.pinned_dest.lock().unwrap();
		if current.map(|c| c.0) != pinned {
			return;
		}
		tracing::info!(
			target = %self.target_name,
			backend = %self.backend,
			endpoint = ?pinned,
			%reason,
			"unpinned stateful MCP session from backend endpoint"
		);
		*current = None;
	}

	pub fn pinned_backend(&self) -> Option<SocketAddr> {
		Some((*self.pinned_dest.lock().unwrap())?.0)
	}

	pub fn target_name(&self) -> &str {
		&self.target_name
	}

	pub fn backend(&self) -> &SimpleBackend {
		&self.backend
	}
}

/// Returns true if the request failed before it reached an upstream endpoint: no endpoint matched,
/// or the connection to it could not be established.
fn is_dial_failure(err: &ProxyError) -> bool {
	match err {
		ProxyError::NoHealthyEndpoints | ProxyError::UpstreamConnectTimeout => true,
		ProxyError::UpstreamCallFailed(err) => err.is_connect(),
		_ => false,
	}
}

#[cfg(test)]
mod tests {
	use std::collections::HashMap;
	use std::sync::Arc;

	use agent_core::strng;
	use wiremock::matchers::method;
	use wiremock::{Mock, MockServer, ResponseTemplate};

	use super::*;
	use crate::ProxyInputs;
	use crate::mcp::tests::{mcp_initialize_body, mock_streamable_http_server};
	use crate::store::{DiscoveryPreviousState as PreviousState, LocalWorkload};
	use crate::test_helpers::proxymock::setup_proxy_test;
	use crate::types::discovery::{NamespacedHostname, NetworkAddress, Service, Workload};

	const SVC_KEY: &str = "default/mcp.default.svc.cluster.local";

	/// A pod of the MCP service: a server that answers every request with its name.
	async fn pod(name: &str) -> MockServer {
		// Not from wiremock's pool: a dropped pod must stop listening.
		let server = MockServer::builder().start().await;
		Mock::given(method("POST"))
			.respond_with(ResponseTemplate::new(200).set_body_string(name))
			.mount(&server)
			.await;
		server
	}

	/// Makes `pods` the service's endpoints, replacing the previous set.
	fn set_endpoints(
		pi: &ProxyInputs,
		pods: &[(&str, SocketAddr)],
		prev: PreviousState,
	) -> PreviousState {
		let svc = Service {
			name: strng::literal!("mcp"),
			namespace: strng::literal!("default"),
			hostname: strng::literal!("mcp.default.svc.cluster.local"),
			vips: vec![NetworkAddress {
				network: strng::EMPTY,
				address: "10.0.0.1".parse().unwrap(),
			}],
			ports: HashMap::from([(80, 0)]),
			..Default::default()
		};
		let workloads = pods
			.iter()
			.map(|(name, addr)| LocalWorkload {
				workload: Workload {
					uid: strng::new(name),
					name: strng::new(name),
					namespace: strng::literal!("default"),
					workload_ips: vec![addr.ip()],
					..Default::default()
				},
				services: HashMap::from([(SVC_KEY.to_string(), HashMap::from([(80, addr.port())]))]),
			})
			.collect();
		pi.stores
			.discovery
			.sync_local(vec![svc], workloads, prev)
			.unwrap()
	}

	fn stateful_client(pi: Arc<ProxyInputs>) -> McpHttpClient {
		let svc = pi
			.stores
			.read_discovery()
			.services
			.get_by_namespaced_host(&NamespacedHostname {
				namespace: strng::literal!("default"),
				hostname: strng::literal!("mcp.default.svc.cluster.local"),
			})
			.expect("service is in the store");
		McpHttpClient::new(
			PolicyClient::new(pi),
			SimpleBackend::Service(svc, 80),
			BackendPolicies::default(),
			true,
			"mcp".to_string(),
		)
	}

	/// Sends one HTTP request and returns the name of the endpoint that answered it.
	async fn send(client: &McpHttpClient) -> Result<String, ProxyError> {
		let req = ::http::Request::builder()
			.method(::http::Method::POST)
			.uri("http://mcp.default.svc.cluster.local/mcp")
			.body(crate::http::Body::from("{}"))
			.unwrap();
		let resp = client.call(req).await?;
		let body = crate::http::tests_common::read_body_for_test(resp.into_body()).await;
		Ok(String::from_utf8(body.to_vec()).unwrap())
	}

	async fn mcp_request(
		client: &McpHttpClient,
		message: serde_json::Value,
		session_id: Option<&str>,
	) -> crate::http::Response {
		let mut request = ::http::Request::builder()
			.method(::http::Method::POST)
			.uri("http://localhost/mcp")
			.header("content-type", "application/json")
			.header("accept", "application/json, text/event-stream")
			.header("mcp-protocol-version", "2025-06-18");
		if let Some(session_id) = session_id {
			request = request.header("mcp-session-id", session_id);
		}
		client
			.call(
				request
					.body(crate::http::Body::from(message.to_string()))
					.unwrap(),
			)
			.await
			.unwrap()
	}

	async fn response_message(response: crate::http::Response) -> serde_json::Value {
		let is_sse = response
			.headers()
			.get("content-type")
			.unwrap()
			.to_str()
			.unwrap()
			.starts_with("text/event-stream");
		let bytes = crate::http::read_body_with_limit(response.into_body(), 1024 * 1024)
			.await
			.unwrap();
		let body = String::from_utf8(bytes.to_vec()).unwrap();
		if is_sse {
			let data = body
				.lines()
				.filter_map(|line| line.strip_prefix("data:"))
				.next_back()
				.expect("MCP response has a data event");
			serde_json::from_str(data.trim()).unwrap()
		} else {
			serde_json::from_str(&body).unwrap()
		}
	}

	async fn initialize_session(client: &McpHttpClient) -> String {
		let response = mcp_request(client, mcp_initialize_body(), None).await;
		assert_eq!(response.status(), ::http::StatusCode::OK);
		let session_id = response.headers()["mcp-session-id"]
			.to_str()
			.unwrap()
			.to_owned();
		let message = response_message(response).await;
		assert_eq!(message["result"]["protocolVersion"], "2025-06-18");
		let response = mcp_request(
			client,
			serde_json::json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
			Some(&session_id),
		)
		.await;
		assert_eq!(response.status(), ::http::StatusCode::ACCEPTED);
		session_id
	}

	fn tool_names(message: &serde_json::Value) -> Vec<&str> {
		let mut names = message["result"]["tools"]
			.as_array()
			.unwrap()
			.iter()
			.map(|tool| tool["name"].as_str().unwrap())
			.collect::<Vec<_>>();
		names.sort_unstable();
		names
	}

	#[tokio::test]
	async fn endpoint_replacement_requires_a_new_mcp_session() {
		let proxy = setup_proxy_test("{}").unwrap();
		let first = mock_streamable_http_server(true).await;
		let previous = set_endpoints(&proxy.pi, &[("first", first.addr)], Default::default());
		let client = stateful_client(proxy.pi.clone());
		let first_session_id = initialize_session(&client).await;
		assert_eq!(client.pinned_backend(), Some(first.addr));
		let list_tools = serde_json::json!({
			"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}
		});
		let response = mcp_request(&client, list_tools.clone(), Some(&first_session_id)).await;
		assert_eq!(response.status(), ::http::StatusCode::OK);
		let first_tools = response_message(response).await;
		assert_eq!(first_tools["id"], 2);
		assert!(tool_names(&first_tools).contains(&"echo"));

		let replacement = mock_streamable_http_server(true).await;
		drop(first);
		set_endpoints(&proxy.pi, &[("replacement", replacement.addr)], previous);
		let response = mcp_request(&client, list_tools.clone(), Some(&first_session_id)).await;
		assert_eq!(response.status(), ::http::StatusCode::NOT_FOUND);
		assert_eq!(client.pinned_backend(), Some(replacement.addr));

		let new_session_id = initialize_session(&client).await;
		assert_ne!(new_session_id, first_session_id);
		let response = mcp_request(&client, list_tools, Some(&new_session_id)).await;
		assert_eq!(response.status(), ::http::StatusCode::OK);
		let new_tools = response_message(response).await;
		assert_eq!(new_tools["id"], 2);
		assert_eq!(tool_names(&new_tools), tool_names(&first_tools));
	}

	#[tokio::test]
	async fn endpoint_pin_follows_service_endpoint_replacement() {
		let t = setup_proxy_test("{}").unwrap();
		let a = pod("a").await;
		let prev = set_endpoints(&t.pi, &[("a", *a.address())], Default::default());
		let client = stateful_client(t.pi.clone());

		assert_eq!(send(&client).await.unwrap(), "a");
		assert_eq!(client.pinned_backend(), Some(*a.address()));

		// Pod a is evicted and replaced by pod b.
		let b = pod("b").await;
		drop(a);
		set_endpoints(&t.pi, &[("b", *b.address())], prev);

		assert_eq!(send(&client).await.unwrap(), "b");
		assert_eq!(client.pinned_backend(), Some(*b.address()));
		assert_eq!(send(&client).await.unwrap(), "b");
	}

	#[tokio::test]
	async fn endpoint_pin_stays_on_a_healthy_endpoint() {
		let t = setup_proxy_test("{}").unwrap();
		let a = pod("a").await;
		let b = pod("b").await;
		set_endpoints(
			&t.pi,
			&[("a", *a.address()), ("b", *b.address())],
			Default::default(),
		);
		let client = stateful_client(t.pi.clone());

		let first = send(&client).await.unwrap();
		let pinned = client.pinned_backend();
		for _ in 0..20 {
			assert_eq!(send(&client).await.unwrap(), first);
			assert_eq!(client.pinned_backend(), pinned);
		}
	}

	#[tokio::test]
	async fn failed_dial_to_the_pinned_pod_drops_the_pin() {
		let t = setup_proxy_test("{}").unwrap();
		// Pod a is gone while the service still lists it: the dial is refused.
		let gone = std::net::TcpListener::bind("127.0.0.1:0")
			.unwrap()
			.local_addr()
			.unwrap();
		set_endpoints(&t.pi, &[("a", gone)], Default::default());
		let client = stateful_client(t.pi.clone());
		client.pin_backend(ResolvedDestination(gone));

		let err = send(&client).await.unwrap_err();
		assert!(is_dial_failure(&err), "unexpected error: {err:?}");
		assert_eq!(client.pinned_backend(), None);
	}

	#[test]
	fn only_failures_before_the_upstream_count_as_dial_failures() {
		assert!(is_dial_failure(&ProxyError::NoHealthyEndpoints));
		assert!(is_dial_failure(&ProxyError::UpstreamConnectTimeout));
		assert!(!is_dial_failure(&ProxyError::UpstreamCallTimeout));
		assert!(!is_dial_failure(&ProxyError::RequestTimeout));
	}
}
