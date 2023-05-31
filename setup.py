# This file allows RTD to find the 'actag' module
from setuptools import setup, find_packages

with open("README.md") as f:
    readme = f.read()

setup(
    name="actag",
    version="1.0.0",
    description="AcTag: Opti-Acoustic Fiducial Markers for Underwater Localization and Mapping",
    long_description=readme,
    long_description_content_type="text/markdown",
    author="Kalin Norman, Daniel Butterfield, BYU FRoSt Lab",
    author_email="kalinnorman@byu.edu",
    url="https://bitbucket.org/frostlab/actag/src/master/",
    packages=find_packages('actag_detection/src'),
    package_dir={'': 'actag_detection/src'},
    license='BSD 2-Clause License',
    python_requires=">=3.9",
    install_requires=[
        'opencv-python',
        'matplotlib',
        'numpy'
    ],
)