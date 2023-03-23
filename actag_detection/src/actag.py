import numpy as np
import matplotlib.pyplot as plt
import sys

path_to_actag_detection_src = __file__[:__file__.find("/actag.py")+1]
sys.path.append(path_to_actag_detection_src)

from sonar_parameters import SonarParams
from tag_parameters import AcTagParams
from median_filter import median_filter_multiprocessed
from adaptive_threshold import adaptive_threshold_multiprocessed
from contour_identification import get_contours, convert_contour_list_to_img
from quad_fitting import fit_quadrilaterals_to_contours, add_quads_to_axis
from tag_decoding import decode_tags, add_sample_locations_to_axis, add_detected_tags_to_axis

class AcTag:
    def __init__(self, 
                 min_range: float,
                 max_range: float,
                 horizontal_aperture: float,
                 vertical_aperture: float,
                 tag_family: str,
                 tag_size: float,
                 median_filter_kernel_radius: int,
                 adaptive_threshold_kernel_radius: int,
                 adaptive_threshold_offset: float,
                 contours_tag_size_tolerance: float=0.2,
                 contours_tag_area_tolerance: float=0.2,
                 contours_min_tag_area_ratio: float=0.1,
                 contours_reject_black_shapes: bool=True, 
                 contours_reject_white_shapes: bool=False, 
                 contours_reject_by_tag_size: bool=True,
                 contours_reject_by_area: bool=True,
                 quads_rng: np.random.Generator=np.random.default_rng(),
                 quads_points_per_line_ratio: float=0.1,
                 quads_dist_for_inlier: float=2.5,
                 quads_desired_inlier_ratio: float=0.85,
                 quads_required_inlier_ratio: float=0.8,
                 quads_parallel_threshold: float = 0.9,
                 decoding_num_bit_corrections: int = 4
                 ) -> None:
        self.sonar_parameters = SonarParams(min_range, max_range, horizontal_aperture, vertical_aperture)
        self.actag_parameters = AcTagParams(tag_family, tag_size)
        self.median_filter_kernel_radius = median_filter_kernel_radius
        self.adaptive_threshold_kernel_radius = adaptive_threshold_kernel_radius
        self.adaptive_threshold_offset = adaptive_threshold_offset
        self.contours_tag_size_tolerance = contours_tag_size_tolerance
        self.contours_tag_area_tolerance = contours_tag_area_tolerance
        self.contours_min_tag_area_ratio = contours_min_tag_area_ratio
        self.contours_reject_black_shapes = contours_reject_black_shapes
        self.contours_reject_white_shapes = contours_reject_white_shapes
        self.contours_reject_by_tag_size = contours_reject_by_tag_size
        self.contours_reject_by_area = contours_reject_by_area
        self.quads_rng = quads_rng
        self.quads_points_per_line_ratio = quads_points_per_line_ratio
        self.quads_dist_for_inlier = quads_dist_for_inlier
        self.quads_desired_inlier_ratio = quads_desired_inlier_ratio
        self.quads_required_inlier_ratio = quads_required_inlier_ratio
        self.quads_parallel_threshold = quads_parallel_threshold
        self.decoding_num_bit_corrections = decoding_num_bit_corrections
        if self.decoding_num_bit_corrections < 0:
            raise ValueError('decoding_num_bit_corrections must be >= 0')
        if self.decoding_num_bit_corrections >= self.actag_parameters.tag_fam_hamming_dist / 2:
            raise ValueError('decoding_num_bit_corrections must be between 0 and '
                             f'{np.round(self.actag_parameters.tag_fam_hamming_dist / 2 - 1).astype(int)} '
                             f'with tag family {self.actag_parameters.tag_family}')
        
    def run_detection(self, sonar_img: np.ndarray) -> np.ndarray:
        '''Runs the full detection algorithm on the given sonar image
        
        Args:
        sonar_img (np.ndarray): The sonar image to run the detection algorithm on.
            The image should have the maxumim range and maximum azimuth value as the first entry in the array,
            and the minimum range and minimum azimuth value as the last entry in the array.
        '''
        filtered_img = median_filter_multiprocessed(sonar_img, 
                                            self.median_filter_kernel_radius)
        binarized_img = adaptive_threshold_multiprocessed(filtered_img, 
                                            self.adaptive_threshold_kernel_radius, 
                                            self.adaptive_threshold_offset)
        contour_list = get_contours(binarized_img, 
                                    self.sonar_parameters,
                                    self.actag_parameters,
                                    self.contours_tag_size_tolerance,
                                    self.contours_tag_area_tolerance,
                                    self.contours_min_tag_area_ratio,
                                    self.contours_reject_black_shapes, 
                                    self.contours_reject_white_shapes, 
                                    self.contours_reject_by_tag_size, 
                                    self.contours_reject_by_area)
        quad_list = fit_quadrilaterals_to_contours(contour_list, 
                                    sonar_img.shape, 
                                    self.quads_rng,
                                    self.quads_points_per_line_ratio,
                                    self.quads_dist_for_inlier,
                                    self.quads_desired_inlier_ratio,
                                    self.quads_required_inlier_ratio,
                                    self.quads_parallel_threshold)
        detected_tags = decode_tags(filtered_img, 
                                    quad_list, 
                                    self.sonar_parameters, 
                                    self.actag_parameters,
                                    self.decoding_num_bit_corrections)
        return detected_tags
    
    def visualize_detection(self, sonar_img: np.ndarray) -> np.ndarray:
        fig, ((ax1, ax2, ax3), (ax4, ax5, ax6)) = plt.subplots(2, 3, figsize=(12, 6))
        ax1.imshow(sonar_img, cmap='gray')
        ax1.set_title("Input Image")
        filtered_img = median_filter_multiprocessed(sonar_img, 
                                            self.median_filter_kernel_radius)
        ax2.imshow(filtered_img, cmap='gray')
        ax2.set_title("Filtered Image")
        binarized_img = adaptive_threshold_multiprocessed(filtered_img, 
                                            self.adaptive_threshold_kernel_radius, 
                                            self.adaptive_threshold_offset)
        ax3.imshow(binarized_img, cmap='gray')
        ax3.set_title("Binarized Image")
        contour_list = get_contours(binarized_img, 
                                    self.sonar_parameters,
                                    self.actag_parameters,
                                    self.contours_tag_size_tolerance,
                                    self.contours_tag_area_tolerance,
                                    self.contours_min_tag_area_ratio,
                                    self.contours_reject_black_shapes, 
                                    self.contours_reject_white_shapes, 
                                    self.contours_reject_by_tag_size, 
                                    self.contours_reject_by_area)
        ax4.imshow(convert_contour_list_to_img(contour_list, sonar_img.shape), cmap='gray')
        ax4.set_title("Remaining Contours")
        quad_list = fit_quadrilaterals_to_contours(contour_list, 
                                    sonar_img.shape, 
                                    self.quads_rng,
                                    self.quads_points_per_line_ratio,
                                    self.quads_dist_for_inlier,
                                    self.quads_desired_inlier_ratio,
                                    self.quads_required_inlier_ratio,
                                    self.quads_parallel_threshold)
        ax5.imshow(convert_contour_list_to_img(contour_list, sonar_img.shape), cmap='gray')
        ax5.set_title("Detected Quads")
        add_quads_to_axis(ax5, quad_list)
        add_sample_locations_to_axis(ax5, quad_list, self.actag_parameters, sonar_img.shape)
        detected_tags = decode_tags(filtered_img, 
                                    quad_list, 
                                    self.sonar_parameters, 
                                    self.actag_parameters,
                                    self.decoding_num_bit_corrections)
        ax6.imshow(sonar_img, cmap='gray')
        ax6.set_title("Tag Detections")
        add_detected_tags_to_axis(ax6, detected_tags, sonar_img.shape)
        plt.show()
        