# Coding Standard

This is the coding standard used for writing Docstrings for Sphinx, using the [Sphinx docstring format](https://sphinx-rtd-tutorial.readthedocs.io/en/latest/docstrings.html#the-sphinx-docstring-format). Note that there is currently no standard for the code itself, or the inline comments.

## Python
1. Use ```'''``` when starting and ending docstrings. 

2. A function or class description should start on the line following the ```'''```, as shown below:

```python
'''
My description starts here...
```

3. The text in a docstring should all start at the same indentation level as the starting ```'''```. The
ending ```'''``` should also be on the same indentation level.

4. Each function and class needs a description, and each parameter for each class needs a ```:param:``` and ```:type:``` description. If the function returns something, it should have a ```:return:``` and ```:rtype:``` description. If it returns nothing, it should only have a ```:return:``` description to specify that ```None``` is returned. A class should have no ```return:``` or ```rtype:``` description. Finally, use the ```:raises:``` description to specify any exceptions that may be raised. It should start with the words ```Raised if...```.

5. Each function, class, ```:param:```, ```:return:```, and  ```:raises:``` description should follow [sentence case](https://en.wikipedia.org/wiki/Letter_case#Sentence_case) and end each clause or sentence with a period.

6. Each ```:type:``` and ```:rtype:``` description should contain the type of the parameter without anything else. There should be no period at the end, and the type shouldn't be capitalized unless the type itself is capitalized. If more detail is necessary, include this information in the ```:param:``` or ```:return:``` description.

7. Do not include raw links in docstrings. Instead, follow this guide to [link to external webpages](https://sublime-and-sphinx-guide.readthedocs.io/en/latest/references.html#links-to-external-web-pages).

8. When referencing other functions in the code, use the [:func:](https://stackoverflow.com/questions/71798784/sphinx-autodoc-how-to-cross-link-to-a-function-documented-on-another-page>) directive:

```
:func:`bilateral_filter`
```

9. When referencing other parameters, surround them with double backticks to create the following effect: ```parameter```. Do the same for any calculations, code blocks, file paths, or other code-related text.

10. DEFAULT VALUES? - TODO

### Example Python Docstring

```python
'''
`Median filter <https://en.wikipedia.org/wiki/Median_filter>`_ for 2D images.

:param img: 2D image.
:type img: np.ndarray
:param kernel_radius: Radius of the kernel.
:type kernel_radius: int
:return: Filtered image.
:rtype: np.ndarray
'''
```

## Rust
1. TODO