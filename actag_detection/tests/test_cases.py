import unittest
import sys
import cv2

path_to_actag_detection = __file__[:__file__.find("/tests")+1]
sys.path.append(path_to_actag_detection)

from src.tag_parameters import AcTagParams
from src.median_filter import median_filter, median_filter_multiprocessed
import actag as actag_rust

class TestTagParameters(unittest.TestCase):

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

    # This helper function is used to make sure that parsing a bad
    # family name returns the same error for both Python and Rust
    def helper_family_name_assert_raise(self, family_name, error):
        with self.assertRaises(error) as cm_python:
            tag_params = AcTagParams(family_name, 0.5)
        with self.assertRaises(error) as cm_rust:
            rust_tags = actag_rust.parse_apriltag_family(family_name)

        self.assertMultiLineEqual(str(cm_python.exception), str(cm_rust.exception))

    ''' ========== TEST FUNCTIONS ========== '''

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

    # This test function ensures that the median filter implementations
    # match, including the multithreaded functions
    def test_median_filters(self):
        # ================ TEST 1 ================
        # Run test on small images
        self.helper_assert_four_median_filters_identical([[31, 255], [2, 255]])
        self.helper_assert_four_median_filters_identical([[1, 2, 3, 4], [2, 3, 4, 5]])
        self.helper_assert_four_median_filters_identical([[1, 2, 24, 3, 4], [2, 3, 111, 4, 5], [81, 80, 121, 66, 66]])

        # ================ TEST 2 =================
        # Run the test on a real sonar image
        img_path = "example_scripts/exampleSonarImage.png"
        img = cv2.imread(path_to_actag_detection + img_path, cv2.IMREAD_GRAYSCALE)
        self.helper_assert_four_median_filters_identical(img)

if __name__ == '__main__':
    unittest.main()