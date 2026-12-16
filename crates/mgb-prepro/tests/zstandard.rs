//! Exercise compressed tiles through the same public Terrio API used by preprocessing.
use terrio::{
    DataType, Raster, RasterConfig, RasterWriteOptions, Window, WindowOptions, raster::RasterData,
};

#[test]
fn zstd_windows_cross_tile_boundaries_and_reject_corrupt_frames() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("tiled.tif");
    let name = path.to_str().unwrap();
    let (cols, rows) = (1025, 513);
    let samples: Vec<_> = (0..cols * rows).map(|i| (i * 531 % 65521) as u16).collect();
    let raster = Raster::from_data_native(
        RasterConfig {
            cols,
            rows,
            bands: 1,
            data_type: DataType::U16,
            cell_size: 1.,
            ..Default::default()
        },
        RasterData::U16(samples.clone()),
    )?;
    terrio::write_raster(
        &raster,
        name,
        &RasterWriteOptions {
            compression: Some("ZSTD".into()),
            tile_size: Some(256),
            ..Default::default()
        },
    )?;
    let mut reader = terrio::open_raster_lazy(name)?;
    let options = WindowOptions::default();
    let window = Window::new(254, 255, 771, 258);
    let RasterData::U16(data) = reader.read_geotiff_samples(window, &options)? else {
        panic!("stored sample type changed")
    };
    let expected: Vec<_> = samples
        .chunks_exact(cols)
        .skip(255)
        .flat_map(|row| row[254..].iter().copied())
        .collect();
    assert_eq!(data, expected);
    let mut bytes = std::fs::read(&path)?;
    let frame = bytes
        .windows(4)
        .position(|w| w == [0x28, 0xb5, 0x2f, 0xfd])
        .unwrap();
    bytes[frame] ^= 0xff;
    let bad = dir.path().join("corrupt.tif");
    std::fs::write(&bad, bytes)?;
    let result = terrio::open_raster_lazy(bad.to_str().unwrap())
        .and_then(|mut r| r.read_geotiff_samples(Window::new(0, 0, cols, rows), &options));
    assert!(result.is_err());
    Ok(())
}
