use ndarray::{Array1, ArrayBase, ArrayD, ArrayViewD, Data, IxDyn};
use ninterp::error::InterpolateError;
use ninterp::interpolator::Interpolator;
use ninterp::num_traits::Num;

/// Errors returned when grid shapes cannot form a batch query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryError {
    /// At least one grid or vector is required.
    EmptyInput,
    /// Grid extents conflict under ndarray broadcasting rules.
    IncompatibleShapes {
        /// The shape accumulated so far.
        current: Vec<usize>,
        /// The shape that could not be broadcast with `current`.
        incoming: Vec<usize>,
    },
    /// The requested axis is outside the chosen rank.
    InvalidAxis { axis: usize, max_dim: usize },
}

impl std::fmt::Display for QueryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyInput => write!(formatter, "at least one grid vector is required"),
            Self::IncompatibleShapes { current, incoming } => write!(
                formatter,
                "grid shapes are not broadcast-compatible: {current:?} and {incoming:?}"
            ),
            Self::InvalidAxis { axis, max_dim } => {
                write!(formatter, "axis {axis} is outside the 1..={max_dim} range")
            }
        }
    }
}

impl std::error::Error for QueryError {}

/// Reshape a one-dimensional array as a borrowed, dynamically shaped grid.
///
/// `axis` is one-based. `max_dim` controls the rank and defaults to `axis`.
/// Trailing dimensions are filled with ones, which is useful when matching
/// MATLAB-style axis placement under ndarray's right-aligned broadcasting.
pub fn vec2dim<'a, T>(
    values: &'a Array1<T>,
    axis: usize,
    max_dim: Option<usize>,
) -> Result<ArrayViewD<'a, T>, QueryError> {
    let rank = max_dim.unwrap_or(axis);
    if axis == 0 || axis > rank {
        return Err(QueryError::InvalidAxis {
            axis,
            max_dim: rank,
        });
    }

    let mut shape = vec![1; rank];
    shape[axis - 1] = values.len();
    Ok(values.view().into_shape_with_order(IxDyn(&shape)).unwrap())
}

/// A batch of interpolation query points stored contiguously.
///
/// The point data is stored as `[point0_dim0, point0_dim1, ..., point1_dim0, ...]`.
/// This avoids a separate heap allocation for every query point.
#[derive(Debug)]
pub struct BatchQuery<T> {
    flat_points: Vec<T>,
    point_len: usize,
    shape: Vec<usize>,
}

impl<T: Copy> BatchQuery<T> {
    /// Build query points from already-shaped grids without cloning the grids.
    ///
    /// Grid references may be supplied directly, for example:
    /// `BatchQuery::from_grids(&[&x_grid, &y_grid])`.
    pub fn from_grids<S: Data<Elem = T>>(
        grids: &[&ArrayBase<S, IxDyn>],
    ) -> Result<Self, QueryError> {
        if grids.is_empty() {
            return Err(QueryError::EmptyInput);
        }
        let views: Vec<ArrayViewD<'_, T>> = grids.iter().map(|grid| grid.view()).collect();
        Self::from_grid_views(&views)
    }

    /// Build query points from borrowed grid views without copying grid storage.
    pub fn from_grid_views(grids: &[ArrayViewD<'_, T>]) -> Result<Self, QueryError> {
        if grids.is_empty() {
            return Err(QueryError::EmptyInput);
        }

        let shape = broadcast_shape(grids.iter().map(|grid| grid.shape()))?;
        let point_len = grids.len();
        let point_count = shape.iter().product::<usize>();
        let broadcasted: Vec<ArrayViewD<'_, T>> = grids
            .iter()
            .map(|grid| grid.broadcast(IxDyn(&shape)).unwrap())
            .collect();
        let mut grid_iterators: Vec<_> = broadcasted.iter().map(|grid| grid.iter()).collect();

        let mut flat_points = Vec::with_capacity(point_count * point_len);
        for _ in 0..point_count {
            for grid in &mut grid_iterators {
                flat_points.push(*grid.next().expect("broadcast view length matches shape"));
            }
        }

        Ok(Self {
            flat_points,
            point_len,
            shape,
        })
    }

    /// Build points from one-dimensional axes, using each vector's position as
    /// its dimension. For three vectors of lengths 3, 5, and 7, the result has
    /// broadcast shape `[3, 5, 7]`.
    pub fn from_vecs(vecs: &[&Array1<T>]) -> Result<Self, QueryError> {
        if vecs.is_empty() {
            return Err(QueryError::EmptyInput);
        }

        let rank = vecs.len();
        let shape: Vec<usize> = vecs.iter().map(|axis| axis.len()).collect();
        let point_count = shape.iter().product::<usize>();
        let mut flat_points = Vec::with_capacity(point_count * rank);
        let mut coordinate = vec![0; rank];

        for flat_index in 0..point_count {
            let mut remainder = flat_index;
            for axis in (0..rank).rev() {
                coordinate[axis] = remainder % shape[axis];
                remainder /= shape[axis];
            }
            for (axis, values) in vecs.iter().enumerate() {
                flat_points.push(values[coordinate[axis]]);
            }
        }

        Ok(Self {
            flat_points,
            point_len: rank,
            shape,
        })
    }

    /// The ndarray shape corresponding to the query batch.
    pub fn broadcast_shape(&self) -> &[usize] {
        &self.shape
    }

    /// Number of query points in the batch.
    pub fn point_count(&self) -> usize {
        self.flat_points.len() / self.point_len
    }

    /// Borrow the contiguous point buffer as the slice-of-slices format used by ninterp.
    pub fn as_point_slices(&self) -> Vec<&[T]> {
        self.flat_points.chunks_exact(self.point_len).collect()
    }

    /// The contiguous point buffer, in row-major point order.
    pub fn as_flat_points(&self) -> &[T] {
        &self.flat_points
    }

    /// Interpolate and return the results as an ndarray with the broadcast shape.
    pub fn interpolate<I>(&self, interpolator: &I) -> Result<ArrayD<T>, InterpolateError>
    where
        I: Interpolator<T> + ?Sized,
        T: Num,
    {
        let points = self.as_point_slices();
        let values = interpolator.batch_interpolate(&points)?;
        Ok(ArrayD::from_shape_vec(IxDyn(&self.shape), values)
            .expect("interpolator returns one value per query point"))
    }
}

pub fn broadcast_shape<'a>(
    shapes: impl Iterator<Item = &'a [usize]>,
) -> Result<Vec<usize>, QueryError> {
    let shapes: Vec<&[usize]> = shapes.collect();
    let rank = shapes.iter().map(|shape| shape.len()).max().unwrap_or(0);
    let mut common = vec![1; rank];

    for shape in shapes {
        let offset = rank - shape.len();
        for (axis_offset, &size) in shape.iter().enumerate() {
            let axis = offset + axis_offset;
            let current = common[axis];
            if current == 1 {
                common[axis] = size;
            } else if size != 1 && size != current {
                return Err(QueryError::IncompatibleShapes {
                    current: common,
                    incoming: shape.to_vec(),
                });
            }
        }
    }

    Ok(common)
}
