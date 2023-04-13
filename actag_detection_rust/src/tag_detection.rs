use std::{ops::Mul, fs::File, io::Read};
use nalgebra::{linalg::SVD, Matrix, Const, ArrayStorage, matrix, Matrix3xX};
use substring::Substring;
use pyo3::prelude::*;

/// '''
/// Takes a char value and returns the a vector with the corresponding
/// binary values.
/// 
/// Arguments: c - the char to convert to binary
///
/// Returns: Vec<i32> - a vector containing the four binary values that
///                     correspond to the char (in big-endian order)
/// '''
fn to_binary(c: char) -> Vec<i32> {
    match c {
        '0' => vec![0, 0, 0, 0],
        '1' => vec![0, 0, 0, 1],
        '2' => vec![0, 0, 1, 0],
        '3' => vec![0, 0, 1, 1],
        '4' => vec![0, 1, 0, 0],
        '5' => vec![0, 1, 0, 1],
        '6' => vec![0, 1, 1, 0],
        '7' => vec![0, 1, 1, 1],
        '8' => vec![1, 0, 0, 0],
        '9' => vec![1, 0, 0, 1],
        'a' => vec![1, 0, 1, 0],
        'b' => vec![1, 0, 1, 1],
        'c' => vec![1, 1, 0, 0],
        'd' => vec![1, 1, 0, 1],
        'e' => vec![1, 1, 1, 0],
        'f' => vec![1, 1, 1, 1],
        'A' => vec![1, 0, 1, 0],
        'B' => vec![1, 0, 1, 1],
        'C' => vec![1, 1, 0, 0],
        'D' => vec![1, 1, 0, 1],
        'E' => vec![1, 1, 1, 0],
        'F' => vec![1, 1, 1, 1],
         _  => vec![],
    }
}

/// '''
/// Take the name of a family and parse the tag data bits
/// from it for tag decoding.
/// 
/// Arguments: tag_family: The name of the tag family to use
///
/// Returns: Vec<Vec<i32>> - all of the tag in the family (as their data bits), including
///                          rotations and reversals
/// '''

pub fn parse_apriltag_family(tag_family: String) -> Result<Vec<Vec<i32>>, String> {
    // ===== Make sure the tag_family is valid for sonar_fiducial_marker detection =====

    // Make sure there are only ascii character in our string
    if !tag_family.as_bytes().is_ascii() {
        return Err("AprilTag family string is not ASCII. Please use ASCII characters only.".to_string());
    }

    // Parse the number of data bits in each tag
    let mut tag_family_chars: Vec<char> = tag_family.chars().collect();
    while !tag_family_chars[0].is_digit(10) {
        tag_family_chars.remove(0);
        if tag_family_chars.len() == 0 {
            return Err("AprilTag family string is not valid. Please use a valid AprilTag family string.".to_string());
        }
    }
    let mut h_index = 0;
    for (i, char) in tag_family_chars.iter().enumerate() {
        if *char == 'h' {
            h_index = i;
            break;
        }
    }
    let tag_data_bits = tag_family_chars.iter().take(h_index).collect::<String>().parse::<u64>().unwrap();

    // Check that the number of data bits is divisible by 4
    if tag_data_bits % 4 != 0 { return Err("This AprilTag family doesn't meet specification for use with the sonar_fiducial_marker \
                repository. See the README.md in the \"tag_generation\" folder for information on generating a custom tagSonar \
                AprilTag family for use with this algorithm.".to_string()) }

    // Get the path to the AcTag crate
    // TODO: Fix the way the file is found and opened, right now depending on where you run the file from, this does or doesn't work
    let crate_location = env!("CARGO_MANIFEST_DIR");
    let path_char = match crate_location.contains("/") {
        true => "/",
        false => "\\"
    };

    // Find location of "actag_detection_rust" in the path
    let actag_detection_rust_index = match crate_location.find("actag_detection_rust") {
        Some(index) => index,
        None => return Err("Could not find the actag_detection_rust crate.".to_string())
    };

    // Get a substring of the path that goes to the actag repository
    let actag_location = crate_location.substring(0, actag_detection_rust_index);

    let path_str = format!("{}{}{}{}{}{}{}", actag_location, "actag_families", path_char, "generated_families", path_char, 
                                   tag_family.chars().collect::<String>(), ".java");
    let mut java_file = match File::open(path_str) {
        Ok(file) => file,
        Err(_) => return Err("Could not find the AprilTag family file. Please make sure the file is in the \
                              \"rust_library/apriltag_families\" directory and that the name is correct.".to_string())
    };
    let mut java_file_str = String::new();
    match java_file.read_to_string(&mut java_file_str) {
        Ok(_) => (),
        Err(_) => return Err("Could not read the AprilTag family file.".to_string())
    };

    // Close the java file
    drop(java_file);

    // Find the construction string
    let mut char_index = java_file_str.chars().position(|c| c == '\"').unwrap();
    let mut construction_str = java_file_str.chars().skip(char_index).collect::<String>();
    char_index = construction_str.chars().position(|c| c == ',').unwrap();
    construction_str = construction_str.chars().skip(char_index + 3).collect::<String>();
    char_index = construction_str.chars().position(|c| c == '"').unwrap();
    construction_str = construction_str.chars().take(char_index).collect::<String>();
    
    // Convert construction string to array
    let construction_arr = construction_str.chars().collect::<Vec<char>>();
    let tag_pixels_per_side = (construction_str.len() as f64).sqrt() as u64;

    // Check to make sure construction array is valid
    let mut expected_bit;
    for i in 0..tag_pixels_per_side {
        for j in 0..tag_pixels_per_side {
            // Find out the bit that we expect there
            if i == 0 || j == 0 || i == (tag_pixels_per_side - 1) || j == (tag_pixels_per_side - 1) {
                expected_bit = 'd';
            } else if i == 1 || j == 1 || i == (tag_pixels_per_side - 2) || j == (tag_pixels_per_side - 2) {
                expected_bit = 'b';
            } else {
                expected_bit = 'w';
            }
            // Make sure this bit matches that bit
            if expected_bit != construction_arr[(i*tag_pixels_per_side + j) as usize] {
                return Err("This AprilTag family doesn't meet specification for use with the sonar_fiducial_marker repository. \
                            See the README.md in the \"tag_generation\" folder for information on generating a custom tagSonar \
                            AprilTag family for use with this algorithm.".to_string())
            }
        }
    }

    // ===== AprilTag family is valid, so start parsing the data =====

    // Parse the number of tags within the family
    let mut new_long_str = java_file_str.substring(java_file_str.find("= new long[").unwrap() + 11, 
                                          java_file_str.chars().count());
    new_long_str = new_long_str.substring(0, new_long_str.find("];").unwrap());
    let num_tags_in_family = new_long_str.parse::<u64>().unwrap();

    // For each tag, parse the data bits and put it into a list
    let mut all_tags_lut = Vec::new();
    let mut curr_file_str = java_file_str;
    for _i in 0..num_tags_in_family {
        let mut curr_tag_data_bits: Vec<i32> = Vec::new();

        // Find the index of 0x in the file
        let data_bit_start_index = curr_file_str.find("0x").unwrap();

        // Find the index of UL in the file
        let data_bit_end_index = curr_file_str.find("L").unwrap();

        // Extract the data bits from the file as a string
        let data_bits_str = curr_file_str.substring(data_bit_start_index + 2, data_bit_end_index);
        let data_bits_chars: Vec<char> = data_bits_str.chars().collect();
        for j in 0..data_bits_chars.len() {
            // Take the char, turn it into binary, and put it into the curr_tag_data_bits array
            curr_tag_data_bits.append(&mut to_binary(data_bits_chars[j]));
        }
        
        // Add all of the data bits for this tag to the all_tags_lut array
        all_tags_lut.push(curr_tag_data_bits);

        // Substr the curr_file_str for the next tag
        curr_file_str = curr_file_str.substring(data_bit_end_index + 2, curr_file_str.chars().count()).to_string();
    }

    // Get the number of data bits per side
    let data_bits_str_per_side = tag_data_bits / 4;

    // Create rotations for each tag and add it to the addTags array
    // Do this three times, for 90, 180, and 270 degrees
    for i in 1..4 {
        // For each tag in the all_tags_lut array
        for j in 0..num_tags_in_family {
            let mut rotating_tag: Vec<i32> = all_tags_lut[j as usize].clone();
            // Rotate entries in the tag data_bits_strPerSide*i times
            for _k in 0..(data_bits_str_per_side*i) {
                let temp = rotating_tag.remove(0);
                rotating_tag.push(temp);
            }
            all_tags_lut.push(rotating_tag);
        }
    }

    // Create another copy of each tag, but this one goes counter-clockwise instead of clockwise
    for i in 0..all_tags_lut.len() {
        let mut cc_tag = all_tags_lut[i].clone();
        for j in 1..(cc_tag.len() / 2) {
            let len = cc_tag.len();
            let temp = cc_tag[j];
            cc_tag[j] = cc_tag[len - j];
            cc_tag[len - j] = temp;
        }
        all_tags_lut.push(cc_tag);
    }

    // Return the all_tags_lut array
    Ok(all_tags_lut)
}

// Helper function that makes a thetas vector (like linspace in python)
fn make_thetas_vector(fov_degrees: u64, num_angles: u64) -> Vec<f64> {
    // Initialize theta angles
    let min_theta = -(fov_degrees as f64) / 2.0;
    let max_theta = fov_degrees as f64 / 2.0;

    // Make the theta vector
    let mut thetas = Vec::new();
    let mut index = max_theta;
    let step_value = (max_theta.abs() + min_theta.abs()) / (num_angles as f64 - 1.0);
    let mut iterations = 0;
    while iterations < num_angles {
        thetas.push(index);
        index -= step_value;
        iterations += 1;
    }
    thetas
}

// Helper function that makes a ranges vector (like linspace in python)
fn make_ranges_vector(num_ranges: u64, min_range: f64, max_range: f64) -> Vec<f64> {
    // Make ranges vector
    let mut ranges = Vec::new();
    let mut index = max_range;
    let step_value = (max_range - min_range) / (num_ranges as f64 - 1.0);
    let mut iterations = 0;
    while iterations < num_ranges {
        ranges.push(index);
        index -= step_value;
        iterations += 1;
    }
    ranges
}

/// '''
/// This helper function converts quad points into sonar points.
/// 
/// Arguments: points - a vector with all of the quad points
///            num_ranges - the number of ranges in the sonar data
///            num_angles - the number of angles in the sonar data
///            fov_degrees - the field of view of the sonar in degrees
///            min_range - the minimum range of the sonar data
///            max_range - the maximum range of the sonar data
///
/// Returns: Vec<(f64, f64)> - The sonar points that correspond to the quad points
/// '''
pub fn get_sonar_points(points: &Vec<(i64, i64)>, num_ranges: u64, num_angles: u64,
                        fov_degrees: u64, min_range: f64, max_range: f64) -> Vec<(f64, f64)> {
    // Get the thetas and ranges vectors
    let thetas = make_thetas_vector(fov_degrees, num_angles);
    let ranges = make_ranges_vector(num_ranges, min_range, max_range);

    // Create a vector to hold the sonar points
    let mut sonar_points = Vec::new();

    // Iterate through the points and convert them to sonar points
    for (_i, point) in points.iter().enumerate() {
        // Image rows and columns start from top left, so the maximum range is the 0 index
        let r = ranges[point.0 as usize];

        // Angles are as expected, so the minimum angle is the 0 index
        let th = thetas[point.1 as usize];

        // Convert to sonar coordinates (The origin, or (0, 0) is the center of the sonar)
        let x = r * th.to_radians().sin();
        let y = r * th.to_radians().cos(); // Flip y axis to match image (negative to the left, positive to the right, rather than the other way around)

        // Rotate point so that the sonar is facing north in the axis of the image
        sonar_points.push((-x, y));
    }
    sonar_points
}

/// '''
/// This helper function gets a homography matrix from the ideal tag corners
/// into the sonar frame.
/// 
/// Arguments: sonar_pts - a vector with the sonar points of the four corners of the tag
///            data_bits - the number of data bits in the tag
///
/// Returns: Matrix<f64, Const<3>, Const<3>, ArrayStorage<f64, 3, 3>> - the homography matrix
/// '''
pub fn get_homography(sonar_pts: Vec<(f64, f64)>, data_bits: u64) -> Matrix<f64, Const<3>, Const<3>, ArrayStorage<f64, 3, 3>> {
    let tag_dim = (data_bits + 4) / 4;
    let tag_points = matrix![
        2.0, 2.0, (tag_dim - 2) as f64, (tag_dim - 2) as f64;
        2.0, (tag_dim - 2) as f64, (tag_dim - 2) as f64, 2.0;
        1.0, 1.0, 1.0, 1.0];
    let sonar_points = matrix![
        sonar_pts[0].0, sonar_pts[1].0, sonar_pts[2].0, sonar_pts[3].0;
        sonar_pts[0].1, sonar_pts[1].1, sonar_pts[2].1, sonar_pts[3].1;
        1.0, 1.0, 1.0, 1.0];

    // The equation we need to solve for the homograph is Y = H @ X or sonar_points = homography @ tag_points
    let tag_points_inv = SVD::new(tag_points, true, true).pseudo_inverse(1e-13).unwrap();
    let homography = sonar_points * tag_points_inv;
    homography
}

/// '''
/// This helper function gets the image coordinates of the data bits for a tag.
/// 
/// Arguments: homography - 3 by 3 homography matrix
///            data_bits - the number of data bits in the tag
///            num_ranges - the number of ranges in the sonar data
///            num_angles - the number of angles in the sonar data
///            fov_degrees - the field of view of the sonar in degrees
///            min_range - the minimum range of the sonar data
///            max_range - the maximum range of the sonar data
///
/// Returns: Vec<(f64, f64)> - img coords of the tag data bits
/// '''
pub fn get_img_coords(homography: Matrix<f64, Const<3>, Const<3>, ArrayStorage<f64, 3, 3>>, data_bits: u64, 
                      num_ranges: u64, num_angles: u64, fov_degrees: u64, min_range: f64, max_range: f64) -> Vec<(u64, u64)> {
    let tag_dim = (data_bits + 4) / 4;
    let mut tag_points = Matrix3xX::from_element(data_bits as usize, 1.0);
    let mut col_idx = 0;

    // Get all of the centers of the data bits in the tag, starting in the bottom left and working around the edge clockwise
    for i in 0..(tag_dim-1) {
        tag_points[col_idx] = 0.5;
        tag_points[1 + col_idx] = 0.5 + (i as f64);
        col_idx += 3;
    }
    for i in 0..(tag_dim-1) {
        tag_points[col_idx] = 0.5 + (i as f64);
        tag_points[1 + col_idx] = (tag_dim as f64) - 0.5;
        col_idx += 3;
    }
    for i in 0..(tag_dim-1) {
        tag_points[col_idx] = (tag_dim as f64) - 0.5;
        tag_points[1 + col_idx] = (tag_dim as f64) - 0.5 - (i as f64);
        col_idx += 3;
    }
    for i in 0..(tag_dim-1) {
        tag_points[col_idx] = (tag_dim as f64) - 0.5 - (i as f64);
        tag_points[1 + col_idx] = 0.5;
        col_idx += 3;
    }

    // Convert the tag points to image points
    let img_points = homography.mul(&tag_points);

    // Get the thetas and ranges vectors
    let thetas = make_thetas_vector(fov_degrees, num_angles);
    let ranges = make_ranges_vector(num_ranges, min_range, max_range);

    let mut img_coords = Vec::new();
    for i in 0..data_bits {
        let x = img_points[(3*i) as usize];
        let y = img_points[(3*i+1) as usize];
        let r = (x.powi(2) + y.powi(2)).sqrt();
        let th = y.atan2(x).to_degrees() - 90.0;
        
        // Do elementwise subtraction
        let mut ranges_temp = Vec::new();
        for i in 0..ranges.len() {
            ranges_temp.push((ranges[i] - r).abs());
        }
        let mut thetas_temp = Vec::new();
        for i in 0..thetas.len() {
            thetas_temp.push((thetas[i] - th).abs());
        }

        // Find the minimums
        let mut r_idx = 0;
        let mut r_min = ranges_temp[0];
        let mut th_idx = 0;
        let mut th_min = thetas_temp[0];
        for i in 1..ranges_temp.len() {
            if ranges_temp[i] < r_min {
                r_idx = i;
                r_min = ranges_temp[i];
            }
        }
        for i in 1..thetas_temp.len() {
            if thetas_temp[i] < th_min {
                th_idx = i;
                th_min = thetas_temp[i];
            }
        }

        img_coords.push((r_idx as u64, th_idx as u64));
    }
    img_coords
}

/// '''
/// Takes a filtered image, corner points of a quad, the corresponding data bits, 
/// and all of the tags in the family, and returns the detected tags in the quad.
///
/// Arguments: filtered_img - the filtered image to decode the potential tag from
///            corner_points - the four corner points of the potential tag
///            data_bit_cords - the image coordinates of the data bits for the potential tag
///            tags_in_family - all of the tag in the family (as their data bits), including
///                             rotations and reversals
///            bit_corrections_allowed - the maximum number of data bit errors to correct
///                                 when decoding tags
///
/// Returns: Vec<Vec<u64>> - A vector that contains the decoded tags. Each tag is a vector, with
///                          the first element being the tag_id, followed by the row value of the 
///                          first point, followed by the column value of the first point, and then
///                          followed by the second, third and fourth points in the same way.
/// '''
pub fn decode_tag(filtered_img: &Vec<Vec<i32>>, mut corner_points: Vec<(i64, i64)>, data_bit_cords: &Vec<(u64, u64)>,
                  tags_in_family: &Vec<Vec<i32>>, bit_corrections_allowed: u64) -> Vec<Vec<u64>> {

    // Get rows and columns
    let rows = filtered_img.len();
    let cols = filtered_img[0].len();

    // Find distances between each pair of data bits
    let mut distances = Vec::new();
    let mut r_dist: i64;
    let mut c_dist: i64;
    for i in 0..(data_bit_cords.len()) {
        if i < (data_bit_cords.len() - 1) {
            r_dist = (data_bit_cords[i].0 as i64) - (data_bit_cords[i+1].0 as i64);
            c_dist = (data_bit_cords[i].1 as i64) - (data_bit_cords[i+1].1 as i64);
        } else {
            r_dist = (data_bit_cords[i].0 as i64) - (data_bit_cords[0].0 as i64);
            c_dist = (data_bit_cords[i].1 as i64) - (data_bit_cords[0].1 as i64);
        }
        distances.push(((r_dist.pow(2) + c_dist.pow(2)) as f64).sqrt());
    }
    
    // Find radii of neighboorhood for each data bit
    let mut radii = Vec::new();
    for i in 0..(distances.len()) {
        if i == 0 {
            radii.push(((distances[distances.len() - 1] + distances[i]) / 8.0).floor() as u64);
        } else {
            radii.push(((distances[i-1] + distances[i]) / 8.0).floor() as u64);
        }
    }
    
    // Calculate the average mean value of each pixel considered part of a data bit
    let mut total_value = 0;
    let mut total_pixel_count = 0;
    for i in 0..(data_bit_cords.len()) {
        // For each pixel in the data bit neighborhood
        for r in (data_bit_cords[i].0 - radii[i])..(data_bit_cords[i].0 + radii[i] + 1) {
            for c in (data_bit_cords[i].1 - radii[i])..(data_bit_cords[i].1 + radii[i] + 1) {
                // If the pixel is in the image
                if r < (rows  as u64) && c < (cols  as u64) {
                    // Add the pixel value to the mean value
                    total_value += filtered_img[r as usize][c as usize];
                    total_pixel_count += 1;
                }
            }
        }
    }
    let average_mean = (total_value as f64) / (total_pixel_count as f64);

    // Calculate the average mean value of each data bit and determine if it is a 1 or a 0
    let mut decoded_data_bits = Vec::new();
    for i in 0..(data_bit_cords.len()) {
        let mut total_value_bit = 0;
        let mut total_pixel_count_bit = 0;

        // For each pixel in the data bit neighborhood
        for r in (data_bit_cords[i].0 - radii[i])..(data_bit_cords[i].0 + radii[i] + 1) {
            for c in (data_bit_cords[i].1 - radii[i])..(data_bit_cords[i].1 + radii[i] + 1) {
                // If the pixel is in the image
                if r < (rows  as u64) && c < (cols as u64) {
                    // Add the pixel value to the mean value
                    total_value_bit += filtered_img[r as usize][c as usize];
                    total_pixel_count_bit += 1;
                }
            }
        }
        
        // Get Average data bit mean
        let average_mean_bit = (total_value_bit as f64) / (total_pixel_count_bit as f64);

        // Assign it a 1 or a 0 based on the average mean value
        if average_mean_bit > average_mean {
            decoded_data_bits.push(1);
        } else {
            decoded_data_bits.push(0);
        }
    }
    
    // Compare decoded data bits to the tags in the family
    let mut decoded_tags = Vec::new();
    let num_in_fam = tags_in_family.len() / 8;
    let num_in_fam_rev = tags_in_family.len() / 2;
    for i in 0..(tags_in_family.len()) {
        let mut hamming_dist: u64 = 0;
        // Calulate the hamming distance between the decoded data bits and the tag in the family
        for j in 0..(tags_in_family[i].len()) {
            hamming_dist += (tags_in_family[i][j] ^ decoded_data_bits[j]) as u64;
        }

        // If the hamming distance less than or equal to the maximum allowed, it has been successfully decoded
        if hamming_dist <= bit_corrections_allowed {             
            // A decoded tag contains the following information -
            // [tag_id, pt1row, pt1col, pt2row, pt2col, pt3row, pt3col, pt4row, pt4col]
            let mut decoded_tag = Vec::new();

            // Flip the corner points if the tag is upside down
            if i >= num_in_fam_rev {
                // Roll the points based on how rotated the tag is
                for _j in 0..(8 - ((i / num_in_fam) as i64)) {
                    let temp = corner_points.pop().unwrap();
                    corner_points.insert(0, temp);
                }

                let temp = corner_points[3].clone();
                corner_points[3] = corner_points[1];
                corner_points[1] = temp;
            }
            else { 
                // Roll the points based on how rotated the tag is
                for _j in 0..((i / num_in_fam) as i64) {
                    let temp = corner_points.pop().unwrap();
                    corner_points.insert(0, temp);
                }
            }

            // Create the decoded tag
            decoded_tag.push((i % num_in_fam) as u64);
            for j in 0..(corner_points.len()) {
                decoded_tag.push(corner_points[j].0 as u64);
                decoded_tag.push(corner_points[j].1 as u64);
            }
            
            // Push the tag to the list of decoded tags
            decoded_tags.push(decoded_tag);
        }
    }

    // Return the result
    decoded_tags
}

/// '''
/// Takes a filtered image and list of quads, and returns all
/// of the successfully decoded tags.
///
/// Arguments: filtered_img - the filtered image to decode the potential tag from
///            quads - each of the quads (with their four corner points) which will be 
///                    potentially decoded as tags
///            tags_in_family - all of the tag in the family (as their data bits), including
///                             rotations and reversals
///            bit_corrections_allowed - the maximum number of data bit errors to correct
///                                 when decoding tags
///
/// Returns: Vec<Vec<u64>> - A vector that contains the decoded tags. Each tag is a vector, with
///                          the first element being the tag_id, followed by the row value of the 
///                          first point, followed by the column value of the first point, and then
///                          followed by the second, third and fourth points in the same way.
/// '''
pub fn tag_detection(filtered_img: &Vec<Vec<i32>>, quads: Vec<Vec<(i64, i64)>>, 
                     tags_in_family: &Vec<Vec<i32>>, bit_corrections_allowed: u64, horizontal_aperture: u64, 
                     min_range: f64, max_range: f64, data_bits: u64) -> Vec<Vec<u64>> {
    // For each quad, try to decode a tag
    let mut decoded_tags = Vec::new();
    for (_i, quad) in quads.into_iter().enumerate() {
        let spts = get_sonar_points(&quad, filtered_img.len() as u64, 
                                         filtered_img[0].len() as u64, horizontal_aperture, min_range, max_range);
        let h = get_homography(spts, data_bits);
        let cds = get_img_coords(h, data_bits, filtered_img.len() as u64, 
                                         filtered_img[0].len() as u64, horizontal_aperture, min_range, max_range);
        let mut tags_detected = decode_tag(filtered_img, quad, &cds, tags_in_family, bit_corrections_allowed);
        if tags_detected.len() > 0 {
            decoded_tags.append(& mut tags_detected);
        }
    }
    decoded_tags
}

/// '''
/// Takes a filtered image, list of quads, AprilTag family, and assorted other information,
/// and returns all of the successfully decoded tags.
/// 
/// This function mainly serves as a bridge between the Rust and Python code.
///
/// Arguments: filtered_img - the filtered image to decode the potential tag from
///            quads - each of the quads (with their four corner points) which will be 
///                    potentially decoded as tags
///            tag_family - name of the AprilTag family to look for in the sonar imagery
///            bit_corrections_allowed - the maximum number of data bit errors to correct
///                                      when decoding tags
///            horizontal_aperture - the horizontal aperture of the sonar
///            min_range - the minimum range of the sonar
///            max_range - the maximum range of the sonar
///
/// Returns: Result<Vec<Vec<i32>>, String> - A Result, with a vector on success, and a String on 
///                          failure. A vector that contains the decoded tags. Each tag is a vector, with
///                          the first element being the tag_id, followed by the row value of the 
///                          first point, followed by the column value of the first point, and then
///                          followed by the second, third and fourth points in the same way.
/// '''
#[pyfunction]
pub fn detect_tags_from_family(filtered_img: Vec<Vec<i32>>, quads: Vec<Vec<(i64, i64)>>, tag_family: String, 
                               bit_corrections_allowed: u64, horizontal_aperture: u64, min_range: f64, 
                               max_range: f64) -> Vec<Vec<u64>> {   

    // Get LUT for the tags in the family
    let tags_in_family = parse_apriltag_family(tag_family.clone()).expect("Error parsing AprilTag family.");

    // Get the number of data bits and hamming distance
    let tag_fam_parts: Vec<&str>;
    let tag_fam: String;
    if tag_family.contains('_') {
        tag_fam_parts = tag_family.split('_').collect();
        tag_fam = tag_fam_parts[0].to_string();
    }
    else {
        tag_fam = tag_family;
    }
    let temp: Vec<&str> = tag_fam.split('h').collect();
    let min_hamming_dist: u64 = temp[1].parse().expect("Unable to parse hamming distance");
    let num_data_bits: u64 = (&temp[0][temp[0].find(char::is_numeric).expect("Failed to find numeric character to extract num data bits")..temp[0].len()]).parse().expect("Unable to parse number of data bits");

    // Restrict the bit_corrections_allowed based on the hamming distance
    let max_bit_corrections_allowed: u64;
    if min_hamming_dist % 2 == 0 {
        max_bit_corrections_allowed = (min_hamming_dist / 2) - 1;
    } else {
        max_bit_corrections_allowed = ((min_hamming_dist as f64) / 2.0).floor() as u64;
    }
    if max_bit_corrections_allowed < bit_corrections_allowed {
        panic!("Bit corrections allowed has been set to {}, which is higher than the maximum bit corrections allowed for this TagSonar family, which is {}. Lower the bit corrections allowed, or use a TagSonar family with a higher hamming distance.", bit_corrections_allowed, max_bit_corrections_allowed);
    } 

    // Run the tag detection algorithm
    tag_detection(&filtered_img, quads, &tags_in_family, bit_corrections_allowed, horizontal_aperture, min_range, max_range, num_data_bits)
}


/// '''
/// Takes a filtered image, list of quads, AprilTag family, and assorted other information,
/// and returns all of the successfully decoded tags.
/// 
/// This function mainly serves as a bridge between the Rust and Python code.
///
/// Arguments: detected_tags - A vector that contains the decoded tags. Each tag is a vector, with
///                          the first element being the tag_id, followed by the row value of the 
///                          first point, followed by the column value of the first point, and then
///                          followed by the second, third and fourth points in the same way.
///            img_shape - the shape of the image in (rows, cols) format.
///            min_range - the minimum range setting of the sonar.
///            max_range - the maximum range setting of the sonar.
///            horizontal_aperture - the horizontal aperture of the sonar
///
/// Returns: Vec<Vec<u64>> - A vector that contains the decoded tags. Each tag is a vector, with
///                          the first element being the tag_id, followed by the range values of the 
///                          first, second, third, and fourth points. This is followed by the azimuth
///                          values of the first, second, third, and fourth points
/// '''
#[pyfunction]
pub fn convert_tag_detections_to_range_azi_locations(detected_tags: Vec<Vec<u64>>, img_shape: (i64, i64), 
                                                     min_range: f64, max_range: f64, horizontal_aperture: u64) -> Vec<Vec<f64>> {
    // Extract number of rows and columns
    let range_bins = img_shape.0;
    let azi_bins = img_shape.1;

    // Initialize arrays
    let mut list_tags_converted: Vec<Vec<f64>> = Vec::new();

    // For each tag in decoded_tags
    for i in 0..detected_tags.len() {
        // Make the tag converted array
        let mut tag_converted = Vec::new();

        // Add the tag id to the detect tag ids array
        tag_converted.push(detected_tags[i][0] as f64);

        // For each corner, find range
        for j in 0..4 {
            let x_val = detected_tags[i][(2*j)+1];
            let step: f64 = (max_range - min_range) / (range_bins as f64);
            let range: f64 = (max_range - (step / 2.0)) - ((x_val as f64) * step);
            tag_converted.push(range);
        }
        // For each corner, find azimuth
        for j in 0..4 {
            let y_val = detected_tags[i][(2*j)+2];
            let step: f64 = (horizontal_aperture as f64) / (azi_bins as f64);
            let azimuth: f64 = (((horizontal_aperture / 2) as f64) - (step / 2.0)) - ((y_val as f64) * step);
            tag_converted.push(azimuth);
        }

        // Add the result to the list_tags_converted vector
        list_tags_converted.push(tag_converted);
    }
    list_tags_converted
}