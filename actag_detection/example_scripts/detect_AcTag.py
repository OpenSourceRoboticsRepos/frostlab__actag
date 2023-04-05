import sys
import cv2

path_to_actag_detection = __file__[:__file__.find("/example_scripts")+1]
sys.path.append(path_to_actag_detection)

from src.actag import AcTag

# Demonstrates the use of the AcTag class
def main():
    # Load the image
    my_sonar_image = cv2.imread(path_to_actag_detection + "/example_scripts/exampleSonarImage.png", cv2.IMREAD_GRAYSCALE)

    # Initialize the AcTag Detector
    detector = AcTag(min_range=0.1, max_range=1.5, horizontal_aperture=1.0472, vertical_aperture=0.20944, tag_family="AcTag24h10", 
                     tag_size=0.130628571428644, median_filter_kernel_radius=4, adaptive_threshold_kernel_radius=8, 
                     adaptive_threshold_offset=1)
    
    # Detect tags in the image
    detected_tags = detector.visualize_detection(my_sonar_image)

    # Parse and print results
    num_detected_tags = len(detected_tags)
    print("Number of Detected Tags: ", num_detected_tags)

    for i in range(0, len(detected_tags)):
        print("==== Tag #" + str(i) + " ====")
        detected_tag = detected_tags[i]
        print("Tag ID: ", detected_tag[0])
        print("Corner Locations: \n", detected_tag[1])
        print("Corner Range & Azimuth Locations: \n", detected_tag[2])

    # Visualize decoded tags on the original image
    output_image = cv2.cvtColor(my_sonar_image, cv2.COLOR_GRAY2RGB)
    for detected_tag in detected_tags:
        corner_locs = detected_tag[1]
        # Extract corner points
        ptA = (corner_locs[0][0], corner_locs[0][1])
        ptB = (corner_locs[1][0], corner_locs[1][1])
        ptC = (corner_locs[2][0], corner_locs[2][1])
        ptD = (corner_locs[3][0], corner_locs[3][1])

        # Reverse x and y to get the correct orientation with cv2.imshow()
        ptA = (ptA[1], ptA[0])
        ptB = (ptB[1], ptB[0])
        ptC = (ptC[1], ptC[0])
        ptD = (ptD[1], ptD[0])

        # Draw the bounding box of the AcTag Square
        color = (0, 255, 0)
        cv2.line(output_image, ptA, ptB, color, 1)
        cv2.putText(output_image, "1", ptA, cv2.FONT_HERSHEY_SIMPLEX, 0.5, color, 1)
        cv2.line(output_image, ptB, ptC, color, 1)
        cv2.putText(output_image, "2", ptB, cv2.FONT_HERSHEY_SIMPLEX, 0.5, color, 1)
        cv2.line(output_image, ptC, ptD, color, 1)
        cv2.putText(output_image, "3", ptC, cv2.FONT_HERSHEY_SIMPLEX, 0.5, color, 1)
        cv2.line(output_image, ptD, ptA, color, 1)
        cv2.putText(output_image, "4", ptD, cv2.FONT_HERSHEY_SIMPLEX, 0.5, color, 1)

        # Put the Tag ID in the center
        center = (int((ptA[0] + ptC[0]) / 2), int((ptA[1] + ptC[1]) / 2))
        cv2.putText(output_image, "#" + str(detected_tag[0]), center,
            cv2.FONT_HERSHEY_SIMPLEX, 0.5, color, 1)
        
    # Show the output image after AcTag detection
    print("Displaying Detected Tags on original image. Press any key while image is selected to quit, or wait 20 seconds.")
    cv2.imshow("Detected Tags", output_image)
    cv2.waitKey(20000)

if __name__ == "__main__":
    main()