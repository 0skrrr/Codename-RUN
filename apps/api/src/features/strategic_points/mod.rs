mod editing;
mod visiting;

pub use editing::{PointRecord, add_point, change_point, list_points, remove_point};
pub use visiting::{PointNear, nearest_point, visit_points};
