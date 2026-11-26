use tonic::{
    transport::{server::TcpIncoming, Server},
    Request, Response, Status,
};
use uuid::Uuid;
use zerpto_proto::referencedata::v1::{
    regions_server::{Regions, RegionsServer},
    Outcome, ResolveAddressRequest, ResolveAddressResponse,
};

/// A sub-district of Indonesia, deep enough for an address. Like many real
/// ones in this stand-in it has no postal code, and the tree ends here.
pub const DISTRICT: Uuid = Uuid::from_u128(0x0192_f3a1_0000_7000_8000_0000_0000_0001);
/// A province of Indonesia, too shallow for an address.
pub const PROVINCE: Uuid = Uuid::from_u128(0x0192_f3a1_0000_7000_8000_0000_0000_0002);

/// Reference-data's `Regions`, knowing the two regions above, Indonesia (which
/// requires a region) and Singapore (typed by hand). Stops when dropped.
pub struct RegionsStub(tokio::task::JoinHandle<()>);

struct Tree;

fn refused(outcome: Outcome) -> ResolveAddressResponse {
    ResolveAddressResponse {
        outcome: outcome.into(),
        ..ResolveAddressResponse::default()
    }
}

#[tonic::async_trait]
impl Regions for Tree {
    async fn resolve_address(
        &self,
        request: Request<ResolveAddressRequest>,
    ) -> Result<Response<ResolveAddressResponse>, Status> {
        let request = request.into_inner();
        let country = request.country.trim().to_uppercase();
        let response = if request.region_id == DISTRICT.to_string() {
            ResolveAddressResponse {
                outcome: Outcome::Ok.into(),
                country: "ID".to_string(),
                province: "DKI Jakarta".to_string(),
                district: "Jakarta Pusat".to_string(),
                sub_district: "Menteng".to_string(),
                village: String::new(),
                postal_code: String::new(),
            }
        } else if request.region_id == PROVINCE.to_string() {
            refused(Outcome::RegionTooShallow)
        } else if !request.region_id.is_empty() {
            refused(Outcome::UnknownRegion)
        } else if country == "ID" {
            refused(Outcome::RegionRequired)
        } else if country == "SG" {
            ResolveAddressResponse {
                outcome: Outcome::Ok.into(),
                country,
                ..ResolveAddressResponse::default()
            }
        } else {
            refused(Outcome::CountryRequired)
        };
        Ok(Response::new(response))
    }
}

impl RegionsStub {
    /// Listens before returning, so the first request finds it.
    pub fn start() -> Self {
        let incoming = TcpIncoming::bind("127.0.0.1:18815".parse().unwrap()).unwrap();
        Self(tokio::spawn(async move {
            Server::builder()
                .add_service(RegionsServer::new(Tree))
                .serve_with_incoming(incoming)
                .await
                .unwrap();
        }))
    }
}

impl Drop for RegionsStub {
    fn drop(&mut self) {
        self.0.abort();
    }
}
