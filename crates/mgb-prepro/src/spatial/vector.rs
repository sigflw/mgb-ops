//! Explicit vector schemas and bounded, random-access FlatGeobuf records.
use super::{
    crs::{CoordTransform, SpatialRef},
    geometry::to_geo,
};
use anyhow::{Context, Result, bail, ensure};
use std::{
    marker::PhantomData,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
use terrio::vector::Geometry as WGeometry;
use terrio::{
    stream::{FeatureWriter, FlatGeobufIndex, FlatGeobufWriteOptions},
    vector::{
        cursor::{FeatureCursor, FeatureLocator, GeometryRead},
        schema::{
            DeclaredCrs, DeclaredField, DeclaredGeometry, DeclaredSchema, Dimension, FieldKind,
        },
    },
};

#[allow(non_snake_case, non_upper_case_globals)]
pub mod OGRFieldType {
    pub const OFTInteger: u32 = 0;
    pub const OFTReal: u32 = 2;
    pub const OFTString: u32 = 4;
    pub const OFTInteger64: u32 = 12;
    pub const OFTBinary: u32 = 8;
    pub const OFTDate: u32 = 9;
    pub const OFTTime: u32 = 10;
    pub const OFTDateTime: u32 = 11;
}
#[allow(non_snake_case, non_upper_case_globals)]
pub mod OGRwkbGeometryType {
    pub const wkbUnknown: u32 = 0;
    pub const wkbPoint: u32 = 1;
    pub const wkbLineString: u32 = 2;
    pub const wkbPolygon: u32 = 3;
    pub const wkbMultiPoint: u32 = 4;
    pub const wkbMultiLineString: u32 = 5;
    pub const wkbMultiPolygon: u32 = 6;
    pub const wkbGeometryCollection: u32 = 7;
}
#[derive(Clone, Debug, PartialEq)]
pub enum FieldValue {
    Integer(i32),
    Integer64(i64),
    Real(f64),
    Text(String),
    Temporal(String),
    RealList(Vec<f64>),
    Binary(Vec<u8>),
}
#[derive(Clone, Debug)]
pub struct FieldDefn {
    name: String,
    ty: u32,
    subtype: u32,
    width: i32,
    precision: i32,
    nullable: bool,
}
impl FieldDefn {
    pub fn new(name: &str, ty: u32) -> Result<Self> {
        Ok(Self {
            name: name.into(),
            ty,
            subtype: 0,
            width: 0,
            precision: 0,
            nullable: true,
        })
    }
    pub fn name(&self) -> String {
        self.name.clone()
    }
    pub fn field_type(&self) -> u32 {
        self.ty
    }
    pub fn subtype(&self) -> u32 {
        self.subtype
    }
    pub fn width(&self) -> i32 {
        self.width
    }
    pub fn precision(&self) -> i32 {
        self.precision
    }
    pub fn is_nullable(&self) -> bool {
        self.nullable
    }
    pub fn set_width(&mut self, n: i32) {
        self.width = n;
    }
    pub fn set_precision(&mut self, n: i32) {
        self.precision = n;
    }
    pub fn set_nullable(&mut self, n: bool) {
        self.nullable = n;
    }
    pub fn set_subtype(&mut self, n: u32) {
        self.subtype = n;
    }
    pub fn add_to_layer(&self, layer: &Layer<'_>) -> Result<()> {
        layer.state.lock().unwrap().schema.fields.push(self.clone());
        Ok(())
    }
}
#[derive(Clone, Debug, Default)]
pub struct Defn {
    fields: Vec<FieldDefn>,
    ty: u32,
}
impl Defn {
    pub fn fields(&self) -> std::vec::IntoIter<FieldDefn> {
        self.fields.clone().into_iter()
    }
    pub fn field_index(&self, name: &str) -> Result<usize> {
        self.fields
            .iter()
            .position(|f| f.name == name)
            .context("Missing field")
    }
    pub fn geometry_type(&self) -> u32 {
        self.ty
    }
    pub fn geom_fields(&self) -> std::vec::IntoIter<GeomDef> {
        vec![GeomDef { ty: self.ty }].into_iter()
    }
}
pub struct GeomDef {
    ty: u32,
}
impl GeomDef {
    pub fn name(&self) -> String {
        String::new()
    }
    pub fn field_type(&self) -> u32 {
        self.ty
    }
}
#[derive(Clone, Debug)]
pub struct Geometry(pub WGeometry);
#[derive(Clone, Copy, Debug)]
#[allow(non_snake_case)]
pub struct Envelope {
    pub MinX: f64,
    pub MinY: f64,
    pub MaxX: f64,
    pub MaxY: f64,
}
impl Geometry {
    pub fn from_wkb(bytes: &[u8]) -> Result<Self> {
        let geometry = WGeometry::from_wkb(bytes)?;
        ensure!(!geometry.is_curved(), "Unsupported curved geometry");
        Ok(Self(geometry))
    }
    pub fn from_wkt(text: &str) -> Result<Self> {
        Ok(Self(super::codec::from_wkt(text)?))
    }
    pub fn wkb(&self) -> Result<Vec<u8>> {
        Ok(super::codec::to_wkb(&self.0))
    }
    pub fn wkb_size(&self) -> usize {
        super::codec::size(&self.0)
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn envelope(&self) -> Envelope {
        let b = self
            .0
            .bbox()
            .unwrap_or(terrio::vector::BBox::new(0., 0., 0., 0.));
        Envelope {
            MinX: b.min_x,
            MinY: b.min_y,
            MaxX: b.max_x,
            MaxY: b.max_y,
        }
    }
    pub fn geometry_count(&self) -> usize {
        match &self.0 {
            WGeometry::Polygon { interiors, .. } => 1 + interiors.len(),
            WGeometry::MultiPolygon(p) => p.len(),
            WGeometry::MultiLineString(p) => p.len(),
            WGeometry::GeometryCollection(p) => p.len(),
            _ => 0,
        }
    }
    pub fn get_geometry(&self, i: usize) -> Self {
        Self(match &self.0 {
            WGeometry::Polygon {
                exterior,
                interiors,
            } => WGeometry::LineString(if i == 0 {
                exterior.0.clone()
            } else {
                interiors[i - 1].0.clone()
            }),
            WGeometry::MultiPolygon(p) => WGeometry::Polygon {
                exterior: p[i].0.clone(),
                interiors: p[i].1.clone(),
            },
            WGeometry::MultiLineString(p) => WGeometry::LineString(p[i].clone()),
            WGeometry::GeometryCollection(p) => p[i].clone(),
            _ => self.0.clone(),
        })
    }
    pub fn point_count(&self) -> usize {
        match &self.0 {
            WGeometry::Point(_) => 1,
            WGeometry::LineString(p) => p.len(),
            _ => 0,
        }
    }
    pub fn get_point(&self, i: i32) -> (f64, f64, f64) {
        let p = match &self.0 {
            WGeometry::Point(p) => p,
            WGeometry::LineString(p) => &p[i as usize],
            _ => unreachable!("point access requires point or line"),
        };
        (p.x, p.y, p.z.unwrap_or(0.))
    }
    pub fn transform(&self, t: &CoordTransform) -> Result<Self> {
        let mut g = self.0.clone();
        if !t.is_identity() {
            transform_geometry(&mut g, t)?;
        }
        Ok(Self(g))
    }
    pub fn length(&self) -> f64 {
        super::geometry::Geometry(to_geo(&self.0))
            .length()
            .unwrap_or(0.)
    }
    pub fn area(&self) -> f64 {
        use geo::Area;
        to_geo(&self.0).unsigned_area()
    }
    pub fn geometry_type(&self) -> u32 {
        self.0.geom_type().wkb_type()
    }
    pub fn is_valid(&self) -> bool {
        super::geometry::Geometry(to_geo(&self.0))
            .is_valid()
            .unwrap_or(false)
    }
}
fn transform_geometry(g: &mut WGeometry, t: &CoordTransform) -> Result<()> {
    let coords = |cs: &mut [terrio::vector::Coord]| -> Result<()> {
        for p in cs {
            let mut x = [p.x];
            let mut y = [p.y];
            t.transform_coords(&mut x, &mut y, &mut [])?;
            p.x = x[0];
            p.y = y[0];
        }
        Ok(())
    };
    match g {
        WGeometry::Point(p) => coords(std::slice::from_mut(p))?,
        WGeometry::LineString(p) | WGeometry::MultiPoint(p) => coords(p)?,
        WGeometry::Polygon {
            exterior,
            interiors,
        } => {
            coords(&mut exterior.0)?;
            for h in interiors {
                coords(&mut h.0)?;
            }
        }
        WGeometry::MultiLineString(ls) => {
            for l in ls {
                coords(l)?;
            }
        }
        WGeometry::MultiPolygon(ps) => {
            for (r, hs) in ps {
                coords(&mut r.0)?;
                for h in hs {
                    coords(&mut h.0)?;
                }
            }
        }
        WGeometry::GeometryCollection(gs) => {
            for g in gs {
                transform_geometry(g, t)?;
            }
        }
        _ => bail!("Unsupported curved geometry"),
    }
    Ok(())
}
#[derive(Clone, Debug)]
pub struct Feature<'a> {
    fid: Option<u64>,
    values: Vec<Option<FieldValue>>,
    geometry: Option<Geometry>,
    error: Option<String>,
    _owner: PhantomData<&'a ()>,
}
impl Feature<'_> {
    pub fn new(defn: Defn) -> Result<Self> {
        Ok(Self {
            fid: None,
            values: vec![None; defn.fields.len()],
            geometry: None,
            error: None,
            _owner: PhantomData,
        })
    }
    pub fn fid(&self) -> Option<u64> {
        self.fid
    }
    pub fn field_count(&self) -> usize {
        self.values.len()
    }
    pub fn geometry(&self) -> Option<&Geometry> {
        self.geometry.as_ref()
    }
    pub fn field(&self, i: usize) -> Result<Option<FieldValue>> {
        if let Some(e) = &self.error {
            bail!("{e}");
        }
        self.values.get(i).cloned().context("Invalid field index")
    }
    pub fn field_as_integer64(&self, i: usize) -> Result<Option<i64>> {
        self.field(i)?
            .map(|v| match v {
                FieldValue::Integer(v) => Ok(v as i64),
                FieldValue::Integer64(v) => Ok(v),
                FieldValue::Real(v) => Ok(v as i64),
                FieldValue::Text(v) => Ok(v.parse()?),
                _ => bail!("Non-integer field"),
            })
            .transpose()
    }
    pub fn field_as_integer(&self, i: usize) -> Result<Option<i32>> {
        self.field_as_integer64(i)?
            .map(|v| Ok(v.try_into()?))
            .transpose()
    }
    pub fn field_as_double(&self, i: usize) -> Result<Option<f64>> {
        self.field(i)?
            .map(|v| match v {
                FieldValue::Integer(v) => Ok(v as f64),
                FieldValue::Integer64(v) => Ok(v as f64),
                FieldValue::Real(v) => Ok(v),
                FieldValue::Text(v) => Ok(v.parse()?),
                _ => bail!("Non-numeric field"),
            })
            .transpose()
    }
    pub fn field_as_string(&self, i: usize) -> Result<Option<String>> {
        Ok(self.field(i)?.map(|v| match v {
            FieldValue::Text(v) => v,
            FieldValue::Integer(v) => v.to_string(),
            FieldValue::Integer64(v) => v.to_string(),
            FieldValue::Real(v) => v.to_string(),
            _ => String::new(),
        }))
    }
    pub fn set_field(&mut self, i: usize, v: &FieldValue) -> Result<()> {
        *self.values.get_mut(i).context("Invalid field index")? = Some(v.clone());
        Ok(())
    }
    pub fn set_field_integer(&mut self, i: usize, v: i32) -> Result<()> {
        self.set_field(i, &FieldValue::Integer(v))
    }
    pub fn set_field_integer64(&mut self, i: usize, v: i64) -> Result<()> {
        self.set_field(i, &FieldValue::Integer64(v))
    }
    pub fn set_field_double(&mut self, i: usize, v: f64) -> Result<()> {
        self.set_field(i, &FieldValue::Real(v))
    }
    pub fn set_field_string(&mut self, i: usize, v: &str) -> Result<()> {
        self.set_field(i, &FieldValue::Text(v.into()))
    }
    pub fn set_field_null(&mut self, i: usize) -> Result<()> {
        *self.values.get_mut(i).context("Invalid field index")? = None;
        Ok(())
    }
    pub fn set_geometry(&mut self, g: Geometry) -> Result<()> {
        self.geometry = Some(g);
        Ok(())
    }
    pub fn create(&self, layer: &Layer<'_>) -> Result<()> {
        layer.state.lock().unwrap().append(self)
    }
}
#[derive(Clone, Copy)]
pub enum LayerCaps {
    OLCRandomRead,
}
#[derive(Default)]
pub struct LayerOptions<'a> {
    pub name: &'a str,
    pub srs: Option<&'a SpatialRef>,
    pub ty: u32,
    pub options: Option<&'a [&'a str]>,
}
struct Source {
    reader: FeatureCursor,
    locators: Vec<FeatureLocator>,
}
impl Source {
    fn len(&self) -> usize {
        self.locators.len()
    }
}
struct LayerState {
    schema: Defn,
    crs: Option<SpatialRef>,
    name: String,
    indexed: bool,
    path: PathBuf,
    source: Option<Source>,
    writer: Option<FeatureWriter>,
    finished: bool,
    rows: Vec<Feature<'static>>,
}
impl LayerState {
    fn read(&mut self, i: usize, ignore_geometry: bool) -> Result<Feature<'static>> {
        let Some(source) = &mut self.source else {
            return self.rows.get(i).cloned().context("Feature missing");
        };
        let loc = source.locators.get(i).context("Feature missing")?;
        let mode = if ignore_geometry {
            GeometryRead::Omit
        } else {
            GeometryRead::Decode
        };
        let f = terrio::with_thread_limit(1, || source.reader.reread(loc, mode))?;
        ensure!(
            !f.geometry.as_ref().is_some_and(WGeometry::is_curved),
            "Unsupported curved geometry"
        );
        from_located(f, &self.schema, i as u64)
    }
    fn append(&mut self, feature: &Feature<'_>) -> Result<()> {
        ensure!(
            !feature
                .values
                .iter()
                .any(|v| matches!(v, Some(FieldValue::RealList(_)))),
            "List fields cannot be serialized"
        );
        ensure!(self.source.is_none(), "Vector is read only");
        self.finished = false;
        if self.path.as_os_str().is_empty()
            || self
                .path
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("gpkg"))
        {
            self.rows.push(Feature {
                fid: Some(self.rows.len() as u64),
                values: feature.values.clone(),
                geometry: feature.geometry.clone(),
                error: None,
                _owner: PhantomData,
            });
            return Ok(());
        }
        self.init_writer()?;
        let row = feature.native(0, &self.schema);
        self.writer.as_mut().unwrap().write_features(&[row])?;
        Ok(())
    }
    fn init_writer(&mut self) -> Result<()> {
        if self.writer.is_some() {
            return Ok(());
        }
        let crs = self
            .crs
            .as_ref()
            .map(|s| -> Result<_> {
                Ok(DeclaredCrs {
                    wkt: Some(s.to_wkt()?),
                    code: s.0.authority().map(|(_, code)| i64::from(code)),
                    ..Default::default()
                })
            })
            .transpose()?;
        let dim = |flag| {
            if (self.schema.ty / 1000) & flag != 0 {
                Dimension::Required
            } else {
                Dimension::Absent
            }
        };
        let schema = DeclaredSchema {
            name: Some(self.name.clone()),
            crs,
            fields: self.schema.fields.iter().map(FieldDefn::native).collect(),
            geometry: Some(DeclaredGeometry {
                kind: (!self.schema.ty.is_multiple_of(1000))
                    .then(|| native_geometry_type(self.schema.ty)),
                z: dim(1u32),
                m: dim(2u32),
                ..Default::default()
            }),
            ..Default::default()
        };
        let options = FlatGeobufWriteOptions {
            index: if self.indexed {
                FlatGeobufIndex::Required
            } else {
                FlatGeobufIndex::Disabled
            },
            ..Default::default()
        };
        self.writer = Some(FeatureWriter::create_flatgeobuf(
            self.path.to_str().context("Invalid vector path")?,
            &schema,
            &options,
        )?);
        Ok(())
    }
    fn finish(&mut self) -> Result<()> {
        if self.source.is_some() || self.finished {
            return Ok(());
        }
        if self.path.as_os_str().is_empty() {
            return Ok(());
        }
        self.init_writer()?;
        if let Some(writer) = self.writer.take() {
            writer.finish()?;
        }
        self.finished = true;
        Ok(())
    }
}
impl FieldDefn {
    fn native(&self) -> DeclaredField {
        use FieldKind as K;
        let kind = match (self.ty, self.subtype) {
            (_, 1) => K::Boolean,
            (_, 2) => K::Int16,
            (_, 3) => K::Float32,
            (_, 4) => K::Json,
            (0, _) => K::Int32,
            (12, _) => K::Int64,
            (2, _) => K::Float64,
            (8, _) => K::Binary,
            (9..=11, _) => K::DateTime,
            _ => K::Text,
        };
        let mut f = DeclaredField::new(&self.name, kind);
        f.width = (self.width >= 0).then_some(self.width);
        f.precision = (self.precision >= 0).then_some(self.precision);
        f.nullable = self.nullable;
        f
    }
    fn from_native(f: &DeclaredField) -> Result<Self> {
        use FieldKind as K;
        let (ty, subtype) = match f.kind {
            K::Boolean => (0, 1),
            K::Int16 => (0, 2),
            K::Int8 | K::UInt8 | K::UInt16 | K::Int32 => (0, 0),
            K::Int64 | K::UInt32 | K::UInt64 => (12, 0),
            K::Float32 => (2, 3),
            K::Float64 => (2, 0),
            K::Json => (4, 4),
            K::Text => (4, 0),
            K::Date => (9, 0),
            K::DateTime => (11, 0),
            K::Binary => (8, 0),
            _ => bail!("Unsupported attribute type for {}", f.name),
        };
        Ok(Self {
            name: f.name.clone(),
            ty,
            subtype,
            width: f.width.unwrap_or(-1),
            precision: f.precision.unwrap_or(-1),
            nullable: f.nullable,
        })
    }
}
impl Feature<'_> {
    fn native(&self, fid: u64, schema: &Defn) -> terrio::Feature {
        use terrio::FieldValue as V;
        let attributes = self
            .values
            .iter()
            .zip(&schema.fields)
            .map(|(v, f)| match v {
                Some(FieldValue::Integer(n)) if f.subtype == 1 => V::Boolean(*n != 0),
                Some(FieldValue::Integer(n)) => V::Integer(i64::from(*n)),
                Some(FieldValue::Integer64(n)) => V::Integer(*n),
                Some(FieldValue::Real(n)) => V::Float(*n),
                Some(FieldValue::Text(v)) => V::Text(v.clone()),
                Some(FieldValue::Temporal(v)) => V::DateTime(v.clone()),
                Some(FieldValue::RealList(_)) => unreachable!("validated on append"),
                Some(FieldValue::Binary(v)) => V::Blob(v.clone()),
                None => V::Null,
            })
            .collect();
        terrio::Feature {
            fid,
            attributes,
            geometry: self.geometry.as_ref().map(|g| g.0.clone()),
        }
    }
}
#[derive(Clone)]
pub struct Layer<'a> {
    state: Arc<Mutex<LayerState>>,
    filter: Option<[f64; 4]>,
    ignore_geometry: bool,
    _owner: PhantomData<&'a ()>,
}
impl Layer<'_> {
    pub fn defn(&self) -> Defn {
        self.state.lock().unwrap().schema.clone()
    }
    pub fn name(&self) -> String {
        self.state.lock().unwrap().name.clone()
    }
    pub fn spatial_ref(&self) -> Option<SpatialRef> {
        self.state.lock().unwrap().crs.clone()
    }
    pub fn feature_count(&self) -> u64 {
        let s = self.state.lock().unwrap();
        s.source.as_ref().map_or(s.rows.len(), |s| s.len()) as u64
    }
    pub fn has_capability(&self, cap: LayerCaps) -> bool {
        match cap {
            LayerCaps::OLCRandomRead => true,
        }
    }
    pub fn feature(&self, fid: u64) -> Option<Feature<'static>> {
        let mut s = self.state.lock().unwrap();
        let i = usize::try_from(fid).ok()?;
        if i >= s.source.as_ref().map_or(s.rows.len(), Source::len) {
            return None;
        }
        Some(s.read(i, false).unwrap_or_else(|e| Feature {
            fid: Some(fid),
            values: vec![],
            geometry: None,
            error: Some(e.to_string()),
            _owner: PhantomData,
        }))
    }
    pub fn features(&mut self) -> Features {
        Features {
            layer: Layer {
                state: self.state.clone(),
                filter: self.filter,
                ignore_geometry: self.ignore_geometry,
                _owner: PhantomData,
            },
            next: 0,
            total: self.feature_count() as usize,
        }
    }
    pub fn set_spatial_filter_rect(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) {
        self.filter = Some([x0, y0, x1, y1]);
    }
    pub fn clear_spatial_filter(&mut self) {
        self.filter = None;
    }
    pub fn set_ignored_geometry(&mut self, ignore: bool) {
        self.ignore_geometry = ignore;
    }
}
pub struct Features {
    layer: Layer<'static>,
    next: usize,
    total: usize,
}
impl Iterator for Features {
    type Item = Feature<'static>;
    fn next(&mut self) -> Option<Self::Item> {
        while self.next < self.total {
            let fid = self.next;
            self.next += 1;
            let result = self
                .layer
                .state
                .lock()
                .unwrap()
                .read(fid, self.layer.ignore_geometry);
            let f = result.unwrap_or_else(|e| Feature {
                fid: Some(fid as u64),
                values: vec![],
                geometry: None,
                error: Some(e.to_string()),
                _owner: PhantomData,
            });
            if let Some(b) = self.layer.filter
                && let Some(g) = &f.geometry
            {
                let e = g.envelope();
                if e.MaxX < b[0] || e.MaxY < b[1] || e.MinX > b[2] || e.MinY > b[3] {
                    continue;
                }
            }
            return Some(f);
        }
        None
    }
}
#[derive(Clone)]
pub struct VectorDataset {
    layers: Arc<Mutex<Vec<Arc<Mutex<LayerState>>>>>,
    path: PathBuf,
}
impl VectorDataset {
    pub fn open(path: &Path) -> Result<Self> {
        ensure!(
            path.extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("fgb") || s.eq_ignore_ascii_case("gpkg")),
            "Supported vector formats are FlatGeobuf and GeoPackage"
        );
        let gpkg = path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("gpkg"));
        let layers = if gpkg {
            terrio::list_layers(path.to_str().context("Invalid GeoPackage path")?)?
                .into_iter()
                .map(Some)
                .collect()
        } else {
            vec![None]
        };
        let mut states = Vec::new();
        for layer in layers {
            let mut reader = FeatureCursor::open(path, layer.as_deref(), Default::default())?;
            let header = reader.schema();
            let name = header.name.clone().or(layer).unwrap_or_default();
            let geometry = header
                .geometry
                .as_ref()
                .context("Expected a spatial layer")?;
            let mut ty = geometry.kind.map_or(0, |kind| kind.wkb_type());
            ensure!(ty <= 7, "Unsupported curved geometry in {name}");
            if geometry.z != Dimension::Absent {
                ty += 1000;
            }
            if geometry.m != Dimension::Absent {
                ty += 2000;
            }
            let fields = header
                .fields
                .iter()
                .map(FieldDefn::from_native)
                .collect::<Result<_>>()?;
            let crs = header
                .crs
                .as_ref()
                .map(|c| {
                    if let Some(wkt) = c.wkt.as_deref().filter(|s| !s.is_empty()) {
                        SpatialRef::from_wkt(wkt)
                    } else {
                        SpatialRef::from_epsg(c.code.context("Missing CRS definition")?.try_into()?)
                    }
                })
                .transpose()?;
            let mut locators = Vec::new();
            while let Some(batch) = reader.read_batch(1024, GeometryRead::Omit)? {
                locators.extend(batch.features.into_iter().map(|f| f.locator));
            }
            states.push(Arc::new(Mutex::new(LayerState {
                schema: Defn { fields, ty },
                crs,
                name,
                indexed: false,
                path: path.into(),
                source: Some(Source { reader, locators }),
                writer: None,
                finished: true,
                rows: vec![],
            })));
        }
        Ok(Self {
            layers: Arc::new(Mutex::new(states)),
            path: path.into(),
        })
    }
    pub fn create(path: &Path) -> Self {
        Self {
            layers: Arc::new(Mutex::new(vec![])),
            path: path.into(),
        }
    }
    pub fn layer_count(&self) -> usize {
        self.layers.lock().unwrap().len()
    }
    pub fn layer(&self, index: usize) -> Result<Layer<'static>> {
        let state = self
            .layers
            .lock()
            .unwrap()
            .get(index)
            .cloned()
            .context("Layer missing")?;
        Ok(Layer {
            state,
            filter: None,
            ignore_geometry: false,
            _owner: PhantomData,
        })
    }
    pub fn layer_by_name(&self, name: &str) -> Result<Layer<'static>> {
        let states = self.layers.lock().unwrap();
        let state = states
            .iter()
            .find(|s| s.lock().unwrap().name == name)
            .cloned()
            .context("Layer missing")?;
        Ok(Layer {
            state,
            filter: None,
            ignore_geometry: false,
            _owner: PhantomData,
        })
    }
    pub fn create_layer(&self, opts: LayerOptions<'_>) -> Result<Layer<'static>> {
        let state = Arc::new(Mutex::new(LayerState {
            schema: Defn {
                fields: vec![],
                ty: opts.ty,
            },
            crs: opts.srs.cloned(),
            name: opts.name.into(),
            indexed: !opts
                .options
                .is_some_and(|o| o.contains(&"SPATIAL_INDEX=NO")),
            path: self.path.clone(),
            source: None,
            writer: None,
            finished: false,
            rows: vec![],
        }));
        self.layers.lock().unwrap().push(state.clone());
        Ok(Layer {
            state,
            filter: None,
            ignore_geometry: false,
            _owner: PhantomData,
        })
    }
    pub fn flush(&self) -> Result<()> {
        if self
            .path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("gpkg"))
        {
            return self.write_gpkg();
        }
        for s in self.layers.lock().unwrap().iter() {
            s.lock().unwrap().finish()?;
        }
        Ok(())
    }
    fn write_gpkg(&self) -> Result<()> {
        let states = self.layers.lock().unwrap();
        if states.iter().all(|s| {
            let state = s.lock().unwrap();
            state.source.is_some() || state.finished
        }) {
            return Ok(());
        }
        let mut layers = Vec::new();
        for state in states.iter() {
            let state = state.lock().unwrap();
            let mut layer = terrio::vector::Layer::new(&state.name);
            layer.geom_type = Some(native_geometry_type(state.schema.ty));
            if let Some(crs) = &state.crs {
                layer.set_crs_wkt(Some(crs.to_wkt()?));
            }
            for f in &state.schema.fields {
                use terrio::ops::vector_schema::{
                    OgrFieldSubType as S, OgrFieldType as T, OgrType, field_def,
                };
                let ty = OgrType {
                    field_type: match f.ty {
                        0 => T::Integer,
                        12 => T::Integer64,
                        2 => T::Real,
                        8 => T::Binary,
                        9 => T::Date,
                        10 => T::Time,
                        11 => T::DateTime,
                        _ => T::String,
                    },
                    subtype: if f.subtype == 1 { S::Boolean } else { S::None },
                };
                let mut field = field_def(
                    &f.name,
                    ty,
                    f.width.max(0) as usize,
                    f.precision.max(0) as usize,
                );
                field.nullable = f.nullable;
                layer.schema.add_field(field);
            }
            for (i, f) in state.rows.iter().enumerate() {
                layer.features.push(f.native(i as u64 + 1, &state.schema));
            }
            layers.push(layer);
        }
        terrio::with_thread_limit(1, || {
            terrio::write_vector(&layers, self.path.to_str().unwrap(), &Default::default())
        })?;
        for s in states.iter() {
            s.lock().unwrap().finished = true;
        }
        Ok(())
    }
}
fn native_geometry_type(t: u32) -> terrio::vector::GeometryType {
    use terrio::vector::GeometryType as T;
    match t % 1000 {
        1 => T::Point,
        2 => T::LineString,
        3 => T::Polygon,
        4 => T::MultiPoint,
        5 => T::MultiLineString,
        6 => T::MultiPolygon,
        _ => T::GeometryCollection,
    }
}
fn from_located(
    f: terrio::vector::cursor::LocatedFeature,
    schema: &Defn,
    fid: u64,
) -> Result<Feature<'static>> {
    ensure!(
        f.attributes.len() == schema.fields.len(),
        "Feature {fid} does not match the declared field count"
    );
    let values = f
        .attributes
        .into_iter()
        .enumerate()
        .map(|(i, v)| {
            Ok(match v {
                terrio::vector::FieldValue::Integer(v) if schema.fields[i].ty == 0 => {
                    Some(FieldValue::Integer(i32::try_from(v).with_context(
                        || format!("Feature {fid}: {} exceeds Int32", schema.fields[i].name),
                    )?))
                }
                terrio::vector::FieldValue::Integer(v) => Some(FieldValue::Integer64(v)),
                terrio::vector::FieldValue::Boolean(v) => Some(FieldValue::Integer(i32::from(v))),
                terrio::vector::FieldValue::Float(v) => Some(FieldValue::Real(v)),
                terrio::vector::FieldValue::Text(v) if matches!(schema.fields[i].ty, 9..=11) => {
                    Some(FieldValue::Temporal(v))
                }
                terrio::vector::FieldValue::Text(v) => Some(FieldValue::Text(v)),
                terrio::vector::FieldValue::Date(v) | terrio::vector::FieldValue::DateTime(v) => {
                    Some(FieldValue::Temporal(v))
                }
                terrio::vector::FieldValue::Blob(v) => Some(FieldValue::Binary(v)),
                terrio::vector::FieldValue::Null => None,
            })
        })
        .collect::<Result<_>>()?;
    Ok(Feature {
        fid: Some(fid),
        values,
        geometry: f.geometry.map(Geometry),
        error: None,
        _owner: PhantomData,
    })
}
impl Drop for VectorDataset {
    fn drop(&mut self) {
        if Arc::strong_count(&self.layers) == 1 {
            let _ = self.flush();
        }
    }
}
