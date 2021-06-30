use crate::affine::GeoTransform;

#[async_std::test]
async fn geotransform_inv() {
    let geo = [
        -75.71809698315035,
        0.0008983152841195215,
        0.0,
        -17.504571626353,
        0.0,
        -0.0008983152841195215,
    ];
    let geo_transform = GeoTransform::new(&geo).unwrap();

    let inv = geo_transform.inv().unwrap();
    let expected_inv = GeoTransform::new(&[
        0.0,
        -0.057127933281983755,
        -5.131889561736631e-05,
        1113.1949079327355,
        -4815.256368405128,
        -4.3256183926921885,
    ])
    .unwrap();
    assert_eq!(inv, expected_inv);
}

#[async_std::test]
async fn test_rowcol_and_xy() {
    let geo = [
        -75.71809698315035,
        0.0008983152841195215,
        0.0,
        -17.504571626353,
        0.0,
        -0.0008983152841195215,
    ];
    let geo_transform = GeoTransform::new(&geo).unwrap();

    let xy = (-37.858599333933114, -8.753184128460619);

    assert_eq!(geo_transform.xy(0, 0), xy);
    assert_eq!(geo_transform.rowcol(xy.0, xy.1), (0, 0));
    assert_eq!(geo_transform.rowcol(-78.0, -23.0), (23917, 1));
}

#[async_std::test]
#[should_panic]
async fn ill_defined_geotransform() {
    let geo = [
        -75.71809698315035,
        0.0008983152841195215,
        0.0,
        -17.504571626353,
        0.0,
    ];
    GeoTransform::new(&geo).unwrap();
}
