import numpy as np

class SonarParams:
    def __init__(self, min_range: float, max_range: float, horizontal_aperture: float, vertical_aperture: float) -> None:
        """Constructor for the SonarParams class.
        
        Args:
            min_range (float): Minimum range of the sonar in meters.
            max_range (float): Maximum range of the sonar in meters.
            horizontal_aperture (float): Horizontal aperture of the sonar in degrees.
            vertical_aperture (float): Vertical aperture of the sonar in degrees.
        """
        # Set the input parameters as attributes of the class
        self.min_range = min_range
        self.max_range = max_range
        self.horizontal_aperture = horizontal_aperture
        self.vertical_aperture = vertical_aperture
        # Calculate additional parameters based on the input parameters
        self.min_azimuth = np.deg2rad(-horizontal_aperture / 2)
        self.max_azimuth = np.deg2rad(horizontal_aperture / 2)
        self.min_elevation = np.deg2rad(np.pi / 2 - vertical_aperture / 2) # TODO: Are the elevation values necessary?
        self.max_elevation = np.deg2rad(np.pi / 2 + vertical_aperture / 2)