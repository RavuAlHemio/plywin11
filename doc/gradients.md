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
> * the angle of the gradient, <math><mi>&phi;</mi></math>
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

<table>
<tr>
<td>
  <math>
    <mtable>
      <mtr>
        <mtd><mi>sin</mi><mo>(</mo><mn>0</mn><mo>°</mo><mo>)</mo></mtd>
        <mtd><mo>=</mo></mtd>
        <mtd><mn>0</mn></mtd>
      </mtr>
      <mtr>
        <mtd><mi>cos</mi><mo>(</mo><mn>0</mn><mo>°</mo><mo>)</mo></mtd>
        <mtd><mo>=</mo></mtd>
        <mtd><mn>1</mn></mtd>
      </mtr>
    </mtable>
  </math>

  ![A horizontal gradient, left black, right white.](gradients-images/gradient-0deg.svg)
</td>
<td>
  <math>
    <mtable>
      <mtr>
        <mtd><mi>sin</mi><mo>(</mo><mn>90</mn><mo>°</mo><mo>)</mo></mtd>
        <mtd><mo>=</mo></mtd>
        <mtd><mn>1</mn></mtd>
      </mtr>
      <mtr>
        <mtd><mi>cos</mi><mo>(</mo><mn>90</mn><mo>°</mo><mo>)</mo></mtd>
        <mtd><mo>=</mo></mtd>
        <mtd><mn>0</mn></mtd>
      </mtr>
    </mtable>
  </math>

  ![A vertical gradient, top black, bottom white.](gradients-images/gradient-90deg.svg)
</td>
<td>
  <math>
    <mtable>
      <mtr>
        <mtd><mi>sin</mi><mo>(</mo><mn>45</mn><mo>°</mo><mo>)</mo></mtd>
        <mtd><mo>=</mo></mtd>
        <mtd><mfrac><mn>1</mn><msqrt><mn>2</mn></msqrt></mfrac></mtd>
      </mtr>
      <mtr>
        <mtd><mi>cos</mi><mo>(</mo><mn>45</mn><mo>°</mo><mo>)</mo></mtd>
        <mtd><mo>=</mo></mtd>
        <mtd><mfrac><mn>1</mn><msqrt><mn>2</mn></msqrt></mfrac></mtd>
      </mtr>
    </mtable>
  </math>

  ![A 45-degree diagonal gradient, top left black, bottom right white.](gradients-images/gradient-45deg.svg)
</td>
</table>

We can see with the horizontal gradient that movement along the <math><mi>y</mi></math> axis has no
effect on the color; similarly, movement along the <math><mi>x</mi></math> axis on the horizontal
gradient has no effect. With the diagonal gradient, moving along either axis has the same effect.

Thus, we can say that

* <math><mi>cos</mi><mo>(</mo><mi>&phi;</mi><mo>)</mo></math> governs to what extent movement
  along the <math><mi>x</mi></math> axis affects <math><mi>t</mi></math>
* <math><mi>sin</mi><mo>(</mo><mi>&phi;</mi><mo>)</mo></math> governs to what extent movement
  along the <math><mi>y</mi></math> axis affects <math><mi>t</mi></math>

Thus, we arrive at the general formula

<math display="block">
  <mi>t</mi>
  <mo>=</mo>
  <mi>m</mi>
  <mo>&#8901;</mo>
  <mo>(</mo>
  <mi>x</mi>
  <mo>&#8901;</mo>
  <mi>cos</mi>
  <mo>(</mo>
  <mi>&phi;</mi>
  <mo>)</mo>
  <mo>+</mo>
  <mi>y</mi>
  <mo>&#8901;</mo>
  <mi>sin</mi>
  <mo>(</mo>
  <mi>&phi;</mi>
  <mo>)</mo>
  <mo>)</mo>
</math>

where <math><mi>m</mi></math> is a scaling coefficient.

To find <math><mi>m</mi></math>, we can calculate the inverse of the diagonal of the shape's
bounding box:

<math display="block">
  <mi>m</mi>
  <mo>=</mo>
  <mfrac>
    <mn>1</mn>
    <msqrt>
      <msup>
        <mi>w</mi>
        <mn>2</mn>
      </msup>
      <mo>+</mo>
      <msup>
        <mi>h</mi>
        <mn>2</mn>
      </msup>
    </msqrt>
  </mfrac>
</math>
