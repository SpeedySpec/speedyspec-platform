//! The privacy ports are object-safe, their values are plain values, and the keys are the container's names.

use serde_json::{Value, json};
use speedyspec_wp_privacy_contracts::{
    PERSONAL_DATA_PAGES, PersonalDataPages, PortError, PrivacyError, RequestId, RequestType,
    StepEnded, USER_REQUESTS, UserRequest, UserRequests, keys,
};

fn request(id: u64) -> UserRequest {
    UserRequest {
        id: RequestId(id),
        user_id: 3,
        email: "a@example.test".into(),
        action_name: "export_personal_data".into(),
        status: "request-pending".into(),
        created: 1,
        modified: 2,
        confirmed: 0,
        completed: 0,
    }
}

struct Fake;

impl UserRequests for Fake {
    fn action_types(&self) -> Vec<String> {
        vec!["export_personal_data".into(), "remove_personal_data".into()]
    }
    fn create(
        &self,
        email: &str,
        _action: &str,
        _status: &str,
    ) -> Result<Result<Option<RequestId>, PrivacyError>, PortError> {
        Ok(if email.is_empty() {
            Err(PrivacyError {
                code: "invalid_email".into(),
                message: "bad".into(),
            })
        } else {
            Ok(Some(RequestId(9)))
        })
    }
    fn send(&self, _id: RequestId) -> Result<Result<(), PrivacyError>, PortError> {
        Ok(Ok(()))
    }
    fn resend(&self, _id: RequestId) -> Result<Result<(), PrivacyError>, PortError> {
        Ok(Ok(()))
    }
    fn complete(&self, _id: RequestId) -> Result<Result<(), PrivacyError>, PortError> {
        Ok(Ok(()))
    }
    fn get(&self, id: RequestId) -> Result<Option<UserRequest>, PortError> {
        Ok((id.0 == 1).then(|| request(1)))
    }
    fn cleanup(&self) -> Result<(), PortError> {
        Ok(())
    }
}

impl PersonalDataPages for Fake {
    fn export_page(
        &self,
        response: Value,
        _exporter_index: i64,
        _email: &str,
        page: i64,
        _request: RequestId,
        _send_as_email: bool,
        _exporter_key: &str,
    ) -> Result<Result<Value, StepEnded>, PortError> {
        Ok(if page > 0 {
            Ok(response)
        } else {
            Err(StepEnded {
                data: json!("ended"),
            })
        })
    }
    fn erasure_page(
        &self,
        response: Value,
        _eraser_index: i64,
        _email: &str,
        _page: i64,
        _request: RequestId,
    ) -> Result<Result<Value, StepEnded>, PortError> {
        Ok(Ok(response))
    }
    fn default_exporters(&self) -> Value {
        json!({})
    }
    fn default_erasers(&self) -> Value {
        json!({})
    }
}

#[test]
fn the_ports_are_object_safe() {
    let requests: &dyn UserRequests = &Fake;
    assert_eq!(requests.action_types().len(), 2);
    assert_eq!(
        requests
            .create("a@example.test", "export_personal_data", "pending")
            .unwrap(),
        Ok(Some(RequestId(9)))
    );
    assert!(requests.create("", "x", "y").unwrap().is_err());
    requests.send(RequestId(1)).unwrap().unwrap();
    requests.resend(RequestId(1)).unwrap().unwrap();
    requests.complete(RequestId(1)).unwrap().unwrap();
    assert_eq!(requests.get(RequestId(1)).unwrap(), Some(request(1)));
    assert_eq!(requests.get(RequestId(2)).unwrap(), None);
    requests.cleanup().unwrap();
    let pages: &dyn PersonalDataPages = &Fake;
    assert_eq!(
        pages
            .export_page(json!(1), 0, "e", 1, RequestId(1), false, "k")
            .unwrap(),
        Ok(json!(1))
    );
    assert_eq!(
        pages
            .export_page(json!(1), 0, "e", 0, RequestId(1), false, "k")
            .unwrap(),
        Err(StepEnded {
            data: json!("ended")
        })
    );
    assert_eq!(
        pages
            .erasure_page(json!(2), 0, "e", 1, RequestId(1))
            .unwrap(),
        Ok(json!(2))
    );
    assert_eq!(pages.default_exporters(), json!({}));
    assert_eq!(pages.default_erasers(), json!({}));
}

#[test]
fn values_are_clone_debug_and_equal() {
    assert_eq!(request(1).clone(), request(1));
    assert!(format!("{:?}", request(1)).contains("a@example.test"));
    let e = PrivacyError {
        code: "c".into(),
        message: "m".into(),
    };
    assert_eq!(e.clone(), e);
    let p = PortError("db".into());
    assert_eq!(p.clone(), p);
    assert_eq!(p.to_string(), "db");
    assert_eq!(RequestId(1), RequestId(1));
}

#[test]
fn request_type_round_trip() {
    assert_eq!(
        RequestType::parse("export_personal_data"),
        Some(RequestType::Export)
    );
    assert_eq!(
        RequestType::parse("remove_personal_data"),
        Some(RequestType::Erase)
    );
    assert_eq!(RequestType::parse("x"), None);
    for t in [RequestType::Export, RequestType::Erase] {
        assert_eq!(RequestType::parse(t.as_str()), Some(t));
    }
    assert_eq!(RequestType::Export.as_str(), "export_personal_data");
    assert_eq!(RequestType::Erase.as_str(), "remove_personal_data");
}

#[test]
fn the_keys_are_the_container_names() {
    assert_eq!(USER_REQUESTS, "SpeedySpec\\WpPrivacy\\UserRequests");
    assert_eq!(
        PERSONAL_DATA_PAGES,
        "SpeedySpec\\WpPrivacy\\PersonalDataPages"
    );
    assert_eq!(keys::USER_REQUESTS, USER_REQUESTS);
}
