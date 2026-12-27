# Gradients

The Windows 11 logo is fundamentally a square with a linear gradient that is subdivided into four
quadrants. The four quadrants can be realized either with a clipping path or by overlaying them with
a cross used for the background.

![How to arrive at a square with four quadrants.](gradients-images/square-quadrants.svg)

## Linear gradient at an angle

Our question is the following:

>Given
> * a linear gradient from color <math><msub><mi>C</mi><mn>1</mn></msub></math> to color
>   <math><msub><mi>C</mi><mn>2</mn></msub></math>
> * an interpolation function <math><msub><mi>C</mi><mi>t</mi></msub><mo>=</mo><mi>terp</mi>
>   <mo>(</mo><msub><mi>C</mi><mn>1</mn></msub><mo>,</mo><msub><mi>C</mi><mn>2</mn></msub><mo>,</mo>
>   <mi>t</mi><mo>)</mo></math> with
>   <math><mn>0</mn><mo>&leq;</mo><mi>t</mi><mo>&lt;</mo><mn>1</mn></math> that allows us to obtain
>   any color between <math><msub><mi>C</mi><mn>1</mn></msub></math> and
>   <math><msub><mi>C</mi><mn>2</mn></msub></math>
> * the origin point of the shape we are filling, assumed to be at Cartesian coordinates
>   <math><mo>(</mo><mn>0</mn><mo>,</mo><mn>0</mn><mo>)</mo></math>
> * the opposite corner of the shape, with Cartesian coordinates
>   <math><mo>(</mo><mi>w</mi><mo>,</mo><mi>h</mi><mo>)</mo></math>, where the color is to be
>   <math><msub><mi>C</mi><mn>2</mn></msub></math>
> * the angle of the gradient, <math><mn>&phi;</mn></math>
>
>derive a function calculating the color of any pixel with Cartesian coordinates
> <math><mo>(</mo><mi>x</mi><mo>,</mo><mi>y</mi><mo>)</mo></math>.

Since the color calculation is done by <math><mi>terp</mi></math>, we can simplify the task to:

>derive a function calculating <math><mi>t</mi></math> for any pixel with Cartesian coordinates
> <math><mo>(</mo><mi>x</mi><mo>,</mo><mi>y</mi><mo>)</mo></math>.

The operation is very similar to converting between Cartesian and polar coordinates. Effectively, we
are attempting to determine how much some distance moved along the <math><mi>x</mi></math> axis
affects <math><mi>t</mi></math> and how much the same distance moved along the
<math><mi>y</mi></math> axis affects <math><mi>t</mi></math>.

Trying some obvious examples with the most common trigonometric functions already hints at the
solution:

<math display="block"><mi>sin</mi><mo>(</mo><mn>0</mn><mo>°</mo><mo>)</mo></math>

TODO
