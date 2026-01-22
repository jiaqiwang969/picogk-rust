use shapekernel::utils::list_operations;

#[test]
fn over_sample_list_inserts_values() {
    let v = vec![0.0f32, 1.0f32];
    let out = list_operations::over_sample_list(&v, 2);
    assert_eq!(out, vec![0.0, 0.5, 1.0]);
}

#[test]
fn index_of_min_max_works() {
    let v = vec![3.0f32, -1.0, 2.0];
    assert_eq!(list_operations::index_of_max_value(&v), Some(0));
    assert_eq!(list_operations::index_of_min_value(&v), Some(1));
    assert_eq!(list_operations::index_of_max_value(&[]), None);
}
