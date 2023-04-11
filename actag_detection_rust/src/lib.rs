use pyo3::prelude::*;
use ndarray::prelude::*;

// Declare all submodules here
pub mod filters;
pub mod contours;
pub mod quad_fitting;
pub mod tag_detection;

#[pyclass]
struct SonarData {
    #[pyo3(get, set)]
    data: Vec<Vec<i32>>
}

#[pymethods]
impl SonarData {
    #[new]
    fn new(data: Vec<Vec<i32>>) -> Self {
        SonarData {
            data
        }
    }
}

#[pyclass]
struct UserParams {
    #[pyo3(get, set)]
    tag_family: String,
    tag_size: f32,
    horizontal_aperture: f32,
    vertical_aperture: f32,
    min_range: f32,
    max_range: f32,
    median_filter_radius: u32,
    adaptive_threshold_radius: u32,
    adaptive_threshold_offset: f32,
    reject_contours: bool,
    contour_area_tolerance: f32,
    min_tag_dim_ratio: f32,
    rng_seed: u64,
    ratio_points_per_line: f32,
    dist_for_inlier: f32,
    required_inlier_percentages: f32,
    desired_inlier_percentage: f32,
    parallel_threshold: f32,
}

#[pymethods]
impl UserParams {
    #[new]
    fn new(tag_family: String, tag_size: f32, horizontal_aperture: f32, vertical_aperture: f32, min_range: f32, max_range: f32, median_filter_radius: u32, adaptive_threshold_radius: u32, adaptive_threshold_offset: f32, reject_contours: bool, contour_area_tolerance: f32, min_tag_dim_ratio: f32, rng_seed: u64, ratio_points_per_line: f32, dist_for_inlier: f32, required_inlier_percentages: f32, desired_inlier_percentage: f32, parallel_threshold: f32) -> Self {
        UserParams {
            tag_family,
            tag_size,
            horizontal_aperture,
            vertical_aperture,
            min_range,
            max_range,
            median_filter_radius,
            adaptive_threshold_radius,
            adaptive_threshold_offset,
            reject_contours,
            contour_area_tolerance,
            min_tag_dim_ratio,
            rng_seed,
            ratio_points_per_line,
            dist_for_inlier,
            required_inlier_percentages,
            desired_inlier_percentage,
            parallel_threshold,
        }
    }
}

// Convenience function to convert from a vector of vectors to a ndarray
fn vec_tup_to_arr2_f32(vec: Vec<(f64, f64)>) -> ndarray::Array2<f64> {
    let mut arr = ndarray::Array2::zeros((vec.len(), 2));
    for i in 0..vec.len() {
        arr[[i, 0]] = vec[i].0;
        arr[[i, 1]] = vec[i].1;
    }
    arr
}

// Convenience function to convert from a ref vector of vectors to a ndarray
fn vec_tup_to_arr2_f32_ref(vec: &Vec<(f64, f64)>) -> ndarray::Array2<f64> {
    let mut arr = ndarray::Array2::zeros((vec.len(), 2));
    for i in 0..vec.len() {
        arr[[i, 0]] = vec[i].0;
        arr[[i, 1]] = vec[i].1;
    }
    arr
}

// // Convenience function to convert from a ndarray to a vector of vectors
// fn arr2_to_vec2_f32(arr: Array2<f32>) -> Vec<Vec<f32>> {
//     let mut vec = Vec::new();
//     for i in 0..arr.shape()[0] {
//         let mut row = Vec::new();
//         for j in 0..arr.shape()[1] {
//             row.push(arr[[i, j]]);
//         }
//         vec.push(row);
//     }
//     vec
// }

// Convenience function to convert from a vector of vectors to a ndarray
pub fn vec2_to_arr2_i32(vec: Vec<Vec<i32>>) -> Array2<i32> {
    let mut arr = Array2::zeros((vec.len(), vec[0].len()));
    for i in 0..vec.len() {
        for j in 0..vec[0].len() {
            arr[[i, j]] = vec[i][j];
        }
    }
    arr
}

// Convenience function to convert from a ndarray to a vector of vectors
pub fn arr2_to_vec2_i32(arr: Array2<i32>) -> Vec<Vec<i32>> {
    let mut vec = Vec::new();
    for i in 0..arr.shape()[0] {
        let mut row = Vec::new();
        for j in 0..arr.shape()[1] {
            row.push(arr[[i, j]]);
        }
        vec.push(row);
    }
    vec
}

// Convenience function to convert from a ndarray to a vector of vectors
pub fn arr2_to_vec2_i32_ref(arr: &Array2<i32>) -> Vec<Vec<i32>> {
    let mut vec = Vec::new();
    for i in 0..arr.shape()[0] {
        let mut row = Vec::new();
        for j in 0..arr.shape()[1] {
            row.push(arr[[i, j]]);
        }
        vec.push(row);
    }
    vec
}

// Flood fill a four connected area based around a seed pixel. Changes the values to a new value.
#[pyfunction]
pub fn flood_fill(mut image: Vec<Vec<i32>>, sr: i32, sc: i32, new_val: i32) -> Vec<Vec<i32>> {
    use std::collections::VecDeque;
    use std::convert::TryFrom;

    let sr = usize::try_from(sr).unwrap();
    let sc = usize::try_from(sc).unwrap();

    let initial_val = image[sr][sc];

    if initial_val == new_val {
        return image;
    }

    let height = image.len();
    let width = image[0].len();

    let mut cells: VecDeque<(usize, usize)> = VecDeque::new();
    cells.push_back((sr, sc));

    while let Some((sr, sc)) = cells.pop_front() {
        let cell = &mut image[sr][sc];

        if *cell != initial_val {
            continue;
        }

        *cell = new_val;

        const OFFSETS: &[(usize, usize)] = &[(0, usize::MAX), (usize::MAX, 0), (0, 1), (1, 0)];

        for (delta_r, delta_c) in OFFSETS.iter().copied() {
            let new_r = sr.wrapping_add(delta_r);
            let new_c = sc.wrapping_add(delta_c);

            if new_r < height && new_c < width {
                cells.push_back((new_r, new_c));
            }
        }
    }

    image
}

// Convert a chain path into a vector of points
fn chain_path_to_vec(row_init: i32, col_init: i32, chain_path: Vec<i32>) -> Vec<(f32, f32)> {
    let mut coords = vec![];
    let mut r = row_init;
    let mut c = col_init;
    coords.push((r as f32, c as f32));
    // Decode path into coordinates
    for i in chain_path {
        match i {
            0 => c += 1,
            1 => {r -= 1; c += 1},
            2 => r -= 1,
            3 => {r -= 1; c -= 1},
            4 => c -= 1,
            5 => {r += 1; c -= 1},
            6 => r += 1,
            7 => {r += 1; c += 1}
            _ => panic!("Invalid chain path")
        }
        coords.push((r as f32, c as f32));
    };
    coords
}

#[pyfunction]
pub fn approx_poly(x: i32, y: i32, path: Vec<i32>, epsilon: f32) -> Vec<(i32, i32)> {
    use geo::geometry::LineString;
    use geo::algorithm::Simplify;

    let path_idxs = chain_path_to_vec(x, y, path);
    let path_linestring = LineString::from(path_idxs);
    let simplified_linestring = path_linestring.simplify(&epsilon);
    let simplified_coords = simplified_linestring.into_inner();
    let mut output_vec = vec![];
    for coord in simplified_coords {
        let (x, y) = coord.x_y();
        let (x, y) = (x as i32, y as i32);
        output_vec.push((x, y));
    }
    output_vec
}

/// A Python module implemented in Rust.
#[pymodule]
fn actag(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_class::<SonarData>()?;

    // Add functions from lib.rs
    m.add_function(wrap_pyfunction!(flood_fill, m)?)?;
    m.add_function(wrap_pyfunction!(approx_poly, m)?)?;

    // Add functions from filters module
    m.add_function(wrap_pyfunction!(filters::median_filter, m)?)?;
    m.add_function(wrap_pyfunction!(filters::median_filter_multithread, m)?)?;
    m.add_function(wrap_pyfunction!(filters::adaptive_threshold, m)?)?;
    m.add_function(wrap_pyfunction!(filters::adaptive_threshold_multithread, m)?)?;
    m.add_function(wrap_pyfunction!(filters::bilateral_filter, m)?)?;
    m.add_function(wrap_pyfunction!(filters::bilateral_filter_multithread, m)?)?;

    // Add functions from the contours module
    m.add_function(wrap_pyfunction!(contours::border_follow_haig_1992, m)?)?;
    m.add_function(wrap_pyfunction!(contours::plot_contours, m)?)?;

    // Add functions from the quad_fitting module
    m.add_function(wrap_pyfunction!(quad_fitting::fit_quadrilaterals_to_contours, m)?)?;

    // Add functions from the tag_detection module
    m.add_function(wrap_pyfunction!(tag_detection::detect_tags_from_family, m)?)?;
    m.add_function(wrap_pyfunction!(tag_detection::convert_tag_detections_to_range_azi_locations, m)?)?;

    // Return Ok
    Ok(())
}