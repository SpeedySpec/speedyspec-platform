//! The port is object-safe, its values are plain values, its key is the container name and its error maps to the
//! admin answer.

use speedyspec_wp_list_tables_contracts::{
    ListPart, ListParts, ListRequest, ListTable, ListTableError, ListTables, keys,
};

fn _object_safe(_: &dyn ListTables) {}

#[test]
fn the_key_is_the_container_name() {
    assert_eq!(keys::LIST_TABLES, "SpeedySpec\\WpListTables\\ListTables");
}

#[test]
fn the_error_maps_to_the_admin_answer() {
    let error = ListTableError::Failed {
        table: "posts".to_owned(),
    };
    assert_eq!(error.to_string(), "The posts list could not be prepared.");
    assert_eq!(error.code(), "admin_list_table_failed");
    assert_eq!(error.status(), 500);
}

#[test]
fn the_request_is_a_plain_value() {
    let request = ListRequest {
        table: ListTable::Terms,
        screen_id: "edit-category".to_owned(),
        query: vec![("taxonomy".to_owned(), "category".to_owned())],
        parts: vec![
            ListPart::Row {
                id: 3,
                level: Some(1),
            },
            ListPart::Rows { ids: vec![1, 2] },
            ListPart::Extra("caption".to_owned()),
        ],
    };
    assert_eq!(request.clone(), request);
    assert_eq!(ListParts::default(), ListParts::default());
}

#[test]
fn the_tree_has_no_php() {
    let manifest = include_str!("../Cargo.toml");
    assert!(!manifest.contains("speedyspec-php"));
    assert!(!manifest.contains("ext-php-rs"));
}
