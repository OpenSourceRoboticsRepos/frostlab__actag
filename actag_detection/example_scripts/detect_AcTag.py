import sys

path_to_actag_detection = __file__[:__file__.find("/example_scripts")+1]
sys.path.append(path_to_actag_detection)

from src.actag import AcTag

def main():
    actagDetector = AcTag(min_range=0.1, max_range=5, horizontal_aperture=60,
                          vertical_aperture=12, tag_family="AcTag24h10", tag_size=0.130628571428644,
                          median_filter_kernel_radius=4, adaptive_threshold_kernel_radius=8, 
                          adaptive_threshold_offset=1)

if __name__ == "__main__":
    main()