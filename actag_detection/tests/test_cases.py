import unittest
import sys
import cv2
import numpy as np

path_to_actag_detection = __file__[:__file__.find("/tests")+1]
sys.path.append(path_to_actag_detection)

from src.tag_parameters import AcTagParams
from src.median_filter import median_filter, median_filter_multiprocessed
from src.adaptive_threshold import adaptive_threshold, adaptive_threshold_multiprocessed
from src.contour_identification import get_contours
from src.quad_fitting import fit_quadrilaterals_to_contours
from src.sonar_parameters import SonarParams
import actag as actag_rust

class TestTagParameters(unittest.TestCase):

    ''' ========== TEST IMAGES ========== '''

    testImg1 = [[31, 255], [2, 255]]
    testImg2 = [[1, 2, 3, 4], [2, 3, 4, 5]]
    testImg3 = [[1, 2, 24, 3, 4], [2, 3, 111, 4, 5], [81, 80, 121, 66, 66]]
    realImg = cv2.imread(path_to_actag_detection + "example_scripts/exampleSonarImage.png", cv2.IMREAD_GRAYSCALE)

    ''' ========== HELPER FUNCTIONS ========== '''

    # This helper function can be used to ensure that two lists 
    # are identical
    def helper_assert_arrays_equal(self, arr1, arr2):
        # Make sure they have the same number of rows and columns
        self.assertEqual(len(arr1), len(arr2))
        self.assertEqual(len(arr1[0]), len(arr2[0]))

        # Make sure each element in the arrays match
        for i in range(0, len(arr1)):
            for j in range(0, len(arr1[0])):
                self.assertEqual(arr1[i][j], arr2[i][j])

    # This helper function asserts that the median filter output
    # of all four actag implementations are identical
    def helper_assert_four_median_filters_identical(self, img):
        # Run the python base median filter function
        python_results = median_filter(img, 4).tolist()

        # Make sure it matches the other three implementations
        self.assertSequenceEqual(python_results, median_filter_multiprocessed(img, 4, None).tolist())
        self.helper_assert_arrays_equal(python_results, actag_rust.median_filter(img, 4))
        self.helper_assert_arrays_equal(python_results, actag_rust.median_filter_multithread(img, 4, None))

    # This helper function makes sure that all four of the adaptive
    # threshold implementations perform the same
    def helper_assert_four_adaptive_thresholds_identical(self, img):
        # Run the python base median filter function
        python_results = adaptive_threshold(img, 8, 1).tolist()

        # Make sure it matches the other three implementations
        self.assertSequenceEqual(python_results, adaptive_threshold_multiprocessed(img, 8, 1, None).tolist())
        self.helper_assert_arrays_equal(python_results, actag_rust.adaptive_threshold(img, 8, 1))
        self.helper_assert_arrays_equal(python_results, actag_rust.adaptive_threshold_multithread(img, 8, 1, None))

    # This helper functions makes sure that the contours extracted 
    # by two different implementations are identical for a provided image.
    def helper_assert_two_contour_functions_identical(self, img, reject):
        # Run the python base get_contours() function
        sonar_params = SonarParams(0.1, 5, 1.0472)
        tag_params = AcTagParams("AcTag24h10", 0.130628571428644)
        python_results = get_contours(img, sonar_params, tag_params, 0.2, 0.2, 0.1, True, False, reject, reject)

        # Get the Rust results
        rust_results = actag_rust.get_contours(img, 0.1, 5.0, 1.0472, 0.130628571428644, 0.2, 0.2, 0.1, True, False, reject, reject)
        
        # Make sure that they're identical
        self.assertEqual(len(python_results), len(rust_results))
        for i in range(len(python_results)):
            # Make sure each contour is identical
            python_contour = python_results[i]
            rust_contour = rust_results[i]
            
            self.assertEqual(len(python_contour), len(rust_contour))
            for j in range(len(python_contour)):
                self.assertEqual(python_contour[j], rust_contour[j])

    # This helper function is used to make sure that parsing a bad
    # family name returns the same error for both Python and Rust
    def helper_family_name_assert_raise(self, family_name, error):
        with self.assertRaises(error) as cm_python:
            tag_params = AcTagParams(family_name, 0.5)
        with self.assertRaises(error) as cm_rust:
            rust_tags = actag_rust.parse_apriltag_family(family_name)

        self.assertMultiLineEqual(str(cm_python.exception), str(cm_rust.exception))

    ''' ========== TEST FUNCTIONS ========== '''

    # This test function ensures that the median filter implementations
    # match, including the multithreaded functions
    def test_median_filters(self):
        self.helper_assert_four_median_filters_identical(self.testImg1)
        self.helper_assert_four_median_filters_identical(self.testImg2)
        self.helper_assert_four_median_filters_identical(self.testImg3)
        self.helper_assert_four_median_filters_identical(self.realImg)

    # This test function ensures that the adaptive threshold implementaitons
    # match for both the Python and Rust sides
    def test_adaptive_thresholds(self):
        self.helper_assert_four_adaptive_thresholds_identical(self.testImg1)
        self.helper_assert_four_adaptive_thresholds_identical(self.testImg2)
        self.helper_assert_four_adaptive_thresholds_identical(self.testImg3)
        self.helper_assert_four_adaptive_thresholds_identical(self.realImg)

    # This test function ensures that the contour identification is identical
    # for Rust and Python
    def test_get_contours(self):
        # Get the thresholded image
        realImgFilt = actag_rust.median_filter_multithread(self.realImg, 4, None)
        realImgThreshold = actag_rust.adaptive_threshold_multithread(realImgFilt, 8, 1)

        # Assert equal functionality
        self.helper_assert_two_contour_functions_identical(realImgThreshold, True)
        self.helper_assert_two_contour_functions_identical(realImgThreshold, False)

    # This test function ensures that the quadrilateral fitting is identical
    def test_fit_quadrilaterals_to_contours(self):
        # Get contours from the real sonar image
        realImgFilt = actag_rust.median_filter_multithread(self.realImg, 4, None)
        realImgThreshold = actag_rust.adaptive_threshold_multithread(realImgFilt, 8, 1)
        realContours = actag_rust.get_contours(realImgThreshold, 0.1, 5.0, 1.0472, 0.130628571428644, 0.2, 0.2, 0.1, True, False, True, True)

        # Get the quadrilaterals from the python function
        python_results = fit_quadrilaterals_to_contours(realContours, (len(realImgThreshold), len(realImgThreshold[0])), 
                                           np.random.default_rng(), 0.1, 2.5, 0.85, 0.8, 0.9)
        
        raise NotImplementedError
        
    # This test function ensures the AcTag family parsing matches,
    # including the error messages
    def test_get_tags_in_family(self):
        # ================ TEST 1 ================
        # Ensure same output for parsing the AcTag24h10 family
        family_name = "AcTag24h10"

        tag_params = AcTagParams(family_name, 0.5)
        python_tags = tag_params.get_tags_in_family()
        rust_tags = actag_rust.parse_apriltag_family(family_name)

        self.assertEqual(python_tags, rust_tags)   

        # ================ TEST 2 ================     
        # Ensure same output for when family_name is invalid
        self.helper_family_name_assert_raise("AcTagNotReal", ValueError)
        self.helper_family_name_assert_raise("AcTag25h10", ValueError)
        self.helper_family_name_assert_raise("AcTag24h100", FileNotFoundError)
        self.helper_family_name_assert_raise("FakeTag24h10", ValueError)
        self.helper_family_name_assert_raise("AcTagh10", ValueError)
        self.helper_family_name_assert_raise("AcTag24h", ValueError)

if __name__ == '__main__':
    unittest.main()