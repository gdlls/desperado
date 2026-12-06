//! Sampling whole volumes, cached and interpolated, with shared corners.

use super::super::function::Axis;
use super::super::kernel::{Fused, MAX_LEAVES, ops};
use super::super::program::{Op, OpIndex, Program};
use super::super::spline::SplineProgram;
use super::{
    CornerColumn, Mask, SamplerContext, Scratch, distance, end_islands, gradient, in_range,
    java_pow, lerp_select, map_in_place, needed, on_border, refine, select_in_range, select_index,
    worth_masking,
};
use crate::mth::{lerp_f, signum_f};
use crate::volume::DensityVolume;
use soulshale_base::math::{floor_div, floor_mod};

impl Program {
    /// `sampleVolume` of instruction `op`.
    pub(super) fn volume(
        &self,
        ctx: &mut SamplerContext,
        op: OpIndex,
        out: &mut [f32],
        v: &DensityVolume,
    ) {
        self.volume_masked(ctx, op, out, v, None);
    }

    /// [`Self::volume`] where only the points of `mask` (if any) must be right: the others may
    /// hold anything. Every instruction is pointwise except those that read other points
    /// (interpolation, slices, surface search), which sample their inputs fully; so the masked
    /// points get exactly the values of the full sampling, and branches (range choices, interval
    /// selects, lerps) only sample their inputs where they are chosen.
    pub(super) fn volume_masked(
        &self,
        ctx: &mut SamplerContext,
        op: OpIndex,
        out: &mut [f32],
        v: &DensityVolume,
        mask: Mask<'_>,
    ) {
        if let Some(fused) = self.fused.get(op as usize).and_then(Option::as_ref) {
            return self.fused_volume(ctx, fused, out, v, mask);
        }
        match self.ops[op as usize] {
            Op::Constant { value } => out.fill(value),
            Op::ContextBound { field, fallback } => ctx.context_volume(field, fallback, out, v),
            Op::Noise {
                noise,
                xz_scale,
                y_scale,
            } => {
                out.fill(0.0);
                let noise = self.noise(noise);
                match mask {
                    Some(mask) => noise.add_to_volume_masked(out, v, xz_scale, y_scale, 1.0, mask),
                    None => noise.add_to_volume(out, v, xz_scale, y_scale, 1.0),
                }
            }
            Op::ShiftedNoiseXz {
                shift_x,
                shift_z,
                noise,
                xz_scale,
                y_scale,
            } => {
                self.volume_masked(ctx, shift_x, out, v, mask);
                let mut shift_z_buffer = ctx.acquire(out.len());
                self.volume_masked(ctx, shift_z, &mut shift_z_buffer, v, mask);
                let noise = self.noise(noise);
                let mut index = 0;
                for z in 0..v.size_z {
                    let base_z = f64::from(v.block_z(z)) * xz_scale;
                    for x in 0..v.size_x {
                        let base_x = f64::from(v.block_x(x)) * xz_scale;
                        for y in 0..v.size_y {
                            if !needed(mask, index) {
                                index += 1;
                                continue;
                            }
                            let nx = base_x + f64::from(out[index]);
                            let ny = f64::from(v.block_y(y)) * y_scale;
                            let nz = base_z + f64::from(shift_z_buffer[index]);
                            out[index] = noise.get(nx, ny, nz);
                            index += 1;
                        }
                    }
                }
                ctx.release(shift_z_buffer);
            }
            Op::ShiftedNoiseXyz {
                shift_x,
                shift_y,
                shift_z,
                noise,
                xz_scale,
                y_scale,
            } => {
                self.volume_masked(ctx, shift_x, out, v, mask);
                let mut shift_y_buffer = ctx.acquire(out.len());
                self.volume_masked(ctx, shift_y, &mut shift_y_buffer, v, mask);
                let mut shift_z_buffer = ctx.acquire(out.len());
                self.volume_masked(ctx, shift_z, &mut shift_z_buffer, v, mask);
                let noise = self.noise(noise);
                let mut index = 0;
                for z in 0..v.size_z {
                    let base_z = f64::from(v.block_z(z)) * xz_scale;
                    for x in 0..v.size_x {
                        let base_x = f64::from(v.block_x(x)) * xz_scale;
                        for y in 0..v.size_y {
                            if !needed(mask, index) {
                                index += 1;
                                continue;
                            }
                            let nx = base_x + f64::from(out[index]);
                            let ny = f64::from(v.block_y(y)) * y_scale
                                + f64::from(shift_y_buffer[index]);
                            let nz = base_z + f64::from(shift_z_buffer[index]);
                            out[index] = noise.get(nx, ny, nz);
                            index += 1;
                        }
                    }
                }
                ctx.release(shift_z_buffer);
                ctx.release(shift_y_buffer);
            }
            Op::ShiftB { noise } => {
                // Sampled as a (z, x) plane so the noise's Y axis runs along block X.
                let transposed = DensityVolume::with_step(
                    v.size_z, v.size_x, 1, v.min_z, v.min_x, 0, v.step_z, v.step_x, 1,
                );
                let mut buffer = ctx.acquire(transposed.len());
                buffer.fill(0.0);
                self.noise(noise)
                    .add_to_volume(&mut buffer, &transposed, 0.25, 0.25, 4.0);
                let size_y = v.size_y as usize;
                for z in 0..v.size_z {
                    for x in 0..v.size_x {
                        let value = buffer[transposed.index(z, x, 0)];
                        let start = v.index(x, 0, z);
                        out[start..start + size_y].fill(value);
                    }
                }
                ctx.release(buffer);
            }
            Op::EndIslands { noise } => {
                let noise = self.noise(noise);
                let size_y = v.size_y as usize;
                for z in 0..v.size_z {
                    let block_z = v.block_z(z);
                    for x in 0..v.size_x {
                        let value = end_islands(noise, v.block_x(x), block_z);
                        let start = v.index(x, 0, z);
                        out[start..start + size_y].fill(value);
                    }
                }
            }
            Op::DistanceToPoint {
                x: px,
                y: py,
                z: pz,
                metric,
            } => {
                let mut index = 0;
                for z in 0..v.size_z {
                    let dz = pz.wrapping_sub(v.block_z(z)) as f32;
                    for x in 0..v.size_x {
                        let dx = px.wrapping_sub(v.block_x(x)) as f32;
                        for y in 0..v.size_y {
                            let dy = py.wrapping_sub(v.block_y(y)) as f32;
                            out[index] = distance(metric, dx, dy, dz);
                            index += 1;
                        }
                    }
                }
            }
            Op::Gradient {
                axis,
                tiling,
                from_coordinate,
                from_value,
                factor,
            } => {
                let compute = |c| gradient(tiling, from_coordinate, from_value, factor, c);
                let size_y = v.size_y as usize;
                match axis {
                    Axis::X => {
                        for x in 0..v.size_x {
                            let value = compute(v.block_x(x));
                            for z in 0..v.size_z {
                                let start = v.index(x, 0, z);
                                out[start..start + size_y].fill(value);
                            }
                        }
                    }
                    Axis::Y => {
                        for y in 0..v.size_y {
                            let value = compute(v.block_y(y));
                            for z in 0..v.size_z {
                                for x in 0..v.size_x {
                                    out[v.index(x, y, z)] = value;
                                }
                            }
                        }
                    }
                    Axis::Z => {
                        let plane = (v.size_x * v.size_y) as usize;
                        for z in 0..v.size_z {
                            let value = compute(v.block_z(z));
                            let start = v.index(0, 0, z);
                            out[start..start + plane].fill(value);
                        }
                    }
                }
            }
            Op::Add { left, right } => {
                self.binary_volume(ctx, left, right, out, v, mask, ops::add);
            }
            Op::Sub { left, right } => {
                self.binary_volume(ctx, left, right, out, v, mask, ops::sub);
            }
            Op::Mul { left, right } => {
                self.binary_volume(ctx, left, right, out, v, mask, ops::mul);
            }
            Op::Div { left, right } => {
                self.binary_volume(ctx, left, right, out, v, mask, ops::div);
            }
            Op::Min {
                left,
                right,
                right_min,
            } => {
                if self.maskable[right as usize] && self.skippable[right as usize] {
                    // `right` is never below `right_min`: where `left` is not above that,
                    // the minimum is `left` and `right` is not sampled (as per point).
                    self.volume_masked(ctx, left, out, v, mask);
                    let mut right_buffer = ctx.acquire(out.len());
                    #[allow(
                        clippy::neg_cmp_op_on_partial_ord,
                        reason = "Java's negated comparison, which lets NaN through like Vanilla"
                    )]
                    let above = |l: f32| !(l <= right_min);
                    if worth_masking(out, |l| !above(l)) {
                        self.volume_branch(ctx, right, &mut right_buffer, v, mask, out, above);
                    } else {
                        self.volume_masked(ctx, right, &mut right_buffer, v, mask);
                    }
                    for (l, &r) in out.iter_mut().zip(right_buffer.iter()) {
                        *l = if above(*l) & (r < *l) { r } else { *l };
                    }
                    ctx.release(right_buffer);
                } else {
                    self.binary_volume(ctx, left, right, out, v, mask, ops::min);
                }
            }
            Op::Max {
                left,
                right,
                right_max,
            } => {
                if self.maskable[right as usize] && self.skippable[right as usize] {
                    // As for the minimum: `right` is never above `right_max`.
                    self.volume_masked(ctx, left, out, v, mask);
                    let mut right_buffer = ctx.acquire(out.len());
                    #[allow(
                        clippy::neg_cmp_op_on_partial_ord,
                        reason = "Java's negated comparison, which lets NaN through like Vanilla"
                    )]
                    let below = |l: f32| !(l >= right_max);
                    if worth_masking(out, |l| !below(l)) {
                        self.volume_branch(ctx, right, &mut right_buffer, v, mask, out, below);
                    } else {
                        self.volume_masked(ctx, right, &mut right_buffer, v, mask);
                    }
                    for (l, &r) in out.iter_mut().zip(right_buffer.iter()) {
                        *l = if below(*l) & (r > *l) { r } else { *l };
                    }
                    ctx.release(right_buffer);
                } else {
                    self.binary_volume(ctx, left, right, out, v, mask, ops::max);
                }
            }
            Op::ConstAdd { input, value } => {
                self.volume_masked(ctx, input, out, v, mask);
                map_in_place(out, |x| ops::cadd(x, value));
            }
            Op::ConstSub { value, input } => {
                self.volume_masked(ctx, input, out, v, mask);
                map_in_place(out, |x| ops::csub(value, x));
            }
            Op::ConstMul { input, value } => {
                self.volume_masked(ctx, input, out, v, mask);
                map_in_place(out, |x| ops::cmul(x, value));
            }
            Op::ConstDiv { value, input } => {
                self.volume_masked(ctx, input, out, v, mask);
                map_in_place(out, |x| ops::cdiv(value, x));
            }
            Op::ConstMin { input, value } => {
                self.volume_masked(ctx, input, out, v, mask);
                map_in_place(out, |x| ops::cmin(x, value));
            }
            Op::ConstMax { input, value } => {
                self.volume_masked(ctx, input, out, v, mask);
                map_in_place(out, |x| ops::cmax(x, value));
            }
            Op::Abs { input } => self.unary_volume(ctx, input, out, v, mask, ops::abs),
            Op::Square { input } => self.unary_volume(ctx, input, out, v, mask, ops::square),
            Op::Cube { input } => self.unary_volume(ctx, input, out, v, mask, ops::cube),
            Op::Sqrt { input } => self.unary_volume(ctx, input, out, v, mask, ops::sqrt),
            Op::LeakyRelu {
                input,
                negative_factor,
            } => self.unary_volume(ctx, input, out, v, mask, |x| {
                ops::leaky_relu(x, negative_factor)
            }),
            Op::Reciprocal { input } => {
                self.unary_volume(ctx, input, out, v, mask, ops::reciprocal)
            }
            Op::Negate { input } => self.unary_volume(ctx, input, out, v, mask, ops::negate),
            Op::Squeeze { input } => self.unary_volume(ctx, input, out, v, mask, ops::squeeze),
            Op::Log { input } => {
                self.unary_volume(ctx, input, out, v, mask, |x| f64::from(x).ln() as f32);
            }
            Op::Sign { input } => self.unary_volume(ctx, input, out, v, mask, signum_f),
            Op::RoundToInteger { mode, input } => {
                self.unary_volume(ctx, input, out, v, mask, |x| mode.round_to_integer(x));
            }
            Op::Round {
                mode,
                input,
                multiple,
            } => {
                self.binary_volume(ctx, input, multiple, out, v, mask, |i, m| {
                    round_multiple(mode, i, m)
                });
            }
            Op::Pow { base, exponent } => {
                self.binary_volume(ctx, base, exponent, out, v, mask, |b, e| {
                    java_pow(f64::from(b), f64::from(e)) as f32
                });
            }
            Op::PowConstBase { base, exponent } => {
                self.unary_volume(ctx, exponent, out, v, mask, |e| {
                    java_pow(base, f64::from(e)) as f32
                });
            }
            Op::PowConstExponent { base, exponent } => {
                self.unary_volume(ctx, base, out, v, mask, |b| {
                    java_pow(f64::from(b), exponent) as f32
                });
            }
            Op::Lerp {
                alpha,
                first,
                second,
            } => {
                self.volume_masked(ctx, alpha, out, v, mask);
                // `first` is read where alpha != 1, `second` where alpha != 0.
                let mut first_buffer = ctx.acquire(out.len());
                self.volume_branch(ctx, first, &mut first_buffer, v, mask, out, |a| a != 1.0);
                let mut second_buffer = ctx.acquire(out.len());
                self.volume_branch(ctx, second, &mut second_buffer, v, mask, out, |a| a != 0.0);
                for ((a, &f), &s) in out
                    .iter_mut()
                    .zip(first_buffer.iter())
                    .zip(second_buffer.iter())
                {
                    *a = lerp_select(*a, f, s);
                }
                ctx.release(second_buffer);
                ctx.release(first_buffer);
            }
            Op::LerpConstFirst {
                alpha,
                first,
                second,
            } => {
                // `second` is read where alpha != 0.
                self.volume_masked(ctx, alpha, out, v, mask);
                let mut second_buffer = ctx.acquire(out.len());
                self.volume_branch(ctx, second, &mut second_buffer, v, mask, out, |a| a != 0.0);
                for (a, &s) in out.iter_mut().zip(second_buffer.iter()) {
                    *a = lerp_select(*a, first, s);
                }
                ctx.release(second_buffer);
            }
            Op::LerpConstSecond {
                alpha,
                first,
                second,
            } => {
                // `first` is read where alpha != 1.
                self.volume_masked(ctx, alpha, out, v, mask);
                let mut first_buffer = ctx.acquire(out.len());
                self.volume_branch(ctx, first, &mut first_buffer, v, mask, out, |a| a != 1.0);
                for (a, &f) in out.iter_mut().zip(first_buffer.iter()) {
                    *a = lerp_select(*a, f, second);
                }
                ctx.release(first_buffer);
            }
            Op::Clamp { input, min, max } => {
                self.unary_volume(ctx, input, out, v, mask, |x| ops::clamp(x, min, max));
            }
            Op::RangeChoice {
                input,
                min_inclusive,
                max_exclusive,
                when_in_range,
                when_out_of_range,
            } => {
                let chosen = |x| in_range(x, min_inclusive, max_exclusive);
                let mut input_buffer = ctx.acquire(out.len());
                if self.maskable[when_in_range as usize]
                    && !self.other_volumes[when_in_range as usize]
                    && !self.other_volumes[input as usize]
                {
                    // The input first, so `when_in_range` is only sampled where it is chosen.
                    // Both sample one volume only, so their caches end up the same.
                    self.volume_masked(ctx, input, &mut input_buffer, v, mask);
                    self.volume_branch(ctx, when_in_range, out, v, mask, &input_buffer, chosen);
                } else {
                    self.volume_masked(ctx, when_in_range, out, v, mask);
                    self.volume_masked(ctx, input, &mut input_buffer, v, mask);
                }
                let mut out_of_range = ctx.acquire(out.len());
                self.volume_branch(
                    ctx,
                    when_out_of_range,
                    &mut out_of_range,
                    v,
                    mask,
                    &input_buffer,
                    |x| !chosen(x),
                );
                select_in_range(
                    out,
                    &input_buffer,
                    &out_of_range,
                    min_inclusive,
                    max_exclusive,
                );
                ctx.release(out_of_range);
                ctx.release(input_buffer);
            }
            Op::RangeChoiceConst {
                input,
                min_inclusive,
                max_exclusive,
                when_in_range,
                when_out_of_range,
            } => {
                self.unary_volume(ctx, input, out, v, mask, |x| {
                    ops::range_choice(
                        x,
                        min_inclusive,
                        max_exclusive,
                        when_in_range,
                        when_out_of_range,
                    )
                });
            }
            Op::IntervalSelectSingle {
                input,
                threshold,
                if_below,
                if_above,
            } => {
                self.volume_masked(ctx, input, out, v, mask);
                let mut below = ctx.acquire(out.len());
                self.volume_branch(ctx, if_below, &mut below, v, mask, out, |x| x < threshold);
                let mut above = ctx.acquire(out.len());
                // The `else` of `x < threshold`, NaN included.
                self.volume_branch(ctx, if_above, &mut above, v, mask, out, |x| {
                    x >= threshold || x.is_nan()
                });
                for i in 0..out.len() {
                    out[i] = if out[i] < threshold {
                        below[i]
                    } else {
                        above[i]
                    };
                }
                ctx.release(above);
                ctx.release(below);
            }
            Op::IntervalSelect { input, table } => {
                self.volume_masked(ctx, input, out, v, mask);
                let table = &self.interval_selects[table as usize];
                let base = ctx.slots.len();
                for (index, &function) in table.functions.iter().enumerate() {
                    let mut buffer = ctx.acquire(out.len());
                    self.volume_branch(ctx, function, &mut buffer, v, mask, out, |x| {
                        select_index(&table.thresholds, x) == index
                    });
                    ctx.slots.push(buffer);
                }
                for (i, value) in out.iter_mut().enumerate() {
                    *value = ctx.slots[base + select_index(&table.thresholds, *value)][i];
                }
                while ctx.slots.len() > base {
                    #[allow(clippy::expect_used, reason = "one slot was pushed per function above")]
                    let buffer = ctx.slots.pop().expect("slot");
                    ctx.release(buffer);
                }
            }
            Op::Cached { cell, input } => match mask {
                Some(mask)
                    if ctx.caching
                        && self
                            .partial_cells
                            .get(cell as usize)
                            .copied()
                            .unwrap_or(false) =>
                {
                    self.volume_cached_masked(ctx, cell, input, out, v, mask);
                }
                _ => self.volume_cached(ctx, cell, input, out, v),
            },
            // No blender is bound (see `SamplerContext::context_field`): the identity.
            Op::BlendDensity { input } => self.volume_masked(ctx, input, out, v, mask),
            Op::Interpolated {
                input,
                cell_size_xz,
                cell_size_y,
                cell_size_xz_inv,
                cell_size_y_inv,
            } => {
                let cell = InterpolationCell {
                    input,
                    size_xz: cell_size_xz,
                    size_y: cell_size_y,
                    size_xz_inv: cell_size_xz_inv,
                    size_y_inv: cell_size_y_inv,
                };
                self.interpolated_volume(ctx, &cell, out, v, mask);
            }
            Op::SliceX { input, x: sx } => {
                if v.size_x == 1 && v.min_x == sx {
                    return self.volume_masked(ctx, input, out, v, mask);
                }
                let input_volume = DensityVolume::with_step(
                    1, v.size_y, v.size_z, sx, v.min_y, v.min_z, v.step_x, v.step_y, v.step_z,
                );
                let mut buffer = ctx.acquire(input_volume.len());
                self.volume(ctx, input, &mut buffer, &input_volume);
                let mut index = 0;
                for z in 0..v.size_z {
                    for _ in 0..v.size_x {
                        for y in 0..v.size_y {
                            out[index] = buffer[input_volume.index(0, y, z)];
                            index += 1;
                        }
                    }
                }
                ctx.release(buffer);
            }
            Op::SliceY { input, y: sy } => {
                if v.size_y == 1 && v.min_y == sy {
                    return self.volume_masked(ctx, input, out, v, mask);
                }
                let input_volume = DensityVolume::with_step(
                    v.size_x, 1, v.size_z, v.min_x, sy, v.min_z, v.step_x, v.step_y, v.step_z,
                );
                let mut buffer = ctx.acquire(input_volume.len());
                self.volume(ctx, input, &mut buffer, &input_volume);
                let size_y = v.size_y as usize;
                for z in 0..v.size_z {
                    for x in 0..v.size_x {
                        let value = buffer[input_volume.index(x, 0, z)];
                        let start = v.index(x, 0, z);
                        out[start..start + size_y].fill(value);
                    }
                }
                ctx.release(buffer);
            }
            Op::SliceZ { input, z: sz } => {
                if v.size_z == 1 && v.min_z == sz {
                    return self.volume_masked(ctx, input, out, v, mask);
                }
                let input_volume = DensityVolume::with_step(
                    v.size_x, v.size_y, 1, v.min_x, v.min_y, sz, v.step_x, v.step_y, v.step_z,
                );
                let mut buffer = ctx.acquire(input_volume.len());
                self.volume(ctx, input, &mut buffer, &input_volume);
                let mut index = 0;
                for _ in 0..v.size_z {
                    for x in 0..v.size_x {
                        for y in 0..v.size_y {
                            out[index] = buffer[input_volume.index(x, y, 0)];
                            index += 1;
                        }
                    }
                }
                ctx.release(buffer);
            }
            Op::SliceXz {
                input,
                x: sx,
                z: sz,
            } => {
                if v.size_x == 1 && v.size_z == 1 && v.min_x == sx && v.min_z == sz {
                    return self.volume_masked(ctx, input, out, v, mask);
                }
                let input_volume = DensityVolume::with_step(
                    1, v.size_y, 1, sx, v.min_y, sz, v.step_x, v.step_y, v.step_z,
                );
                let mut buffer = ctx.acquire(input_volume.len());
                self.volume(ctx, input, &mut buffer, &input_volume);
                let size_y = v.size_y as usize;
                for y in 0..v.size_y {
                    let value = buffer[input_volume.index(0, y, 0)];
                    let mut index = v.index(0, y, 0);
                    for _ in 0..v.size_z * v.size_x {
                        out[index] = value;
                        index += size_y;
                    }
                }
                ctx.release(buffer);
            }
            Op::FindTopSurface {
                density,
                upper_bound,
                lower_bound,
                cell_height,
            } => {
                assert_eq!(
                    v.size_y, 1,
                    "find_top_surface cannot sample with size_y != 1"
                );
                self.volume(ctx, upper_bound, out, v);
                let mut index = 0;
                for z in 0..v.size_z {
                    let block_z = v.block_z(z);
                    for x in 0..v.size_x {
                        let upper = out[index];
                        out[index] = self.find_surface(
                            ctx,
                            density,
                            lower_bound,
                            cell_height,
                            v.block_x(x),
                            block_z,
                            upper,
                        );
                        index += 1;
                    }
                }
            }
            Op::Spline { spline } => {
                self.spline_volume(ctx, &self.splines[spline as usize], out, v, mask);
            }
        }
    }

    /// A region with its kernel: the leaves in the interpreter's order with the same mask, the
    /// first into `out`, then the fused pass.
    fn fused_volume(
        &self,
        ctx: &mut SamplerContext,
        fused: &Fused,
        out: &mut [f32],
        v: &DensityVolume,
        mask: Mask<'_>,
    ) {
        let base = ctx.slots.len();
        if let Some((&first, rest)) = fused.leaves.split_first() {
            self.volume_masked(ctx, first, out, v, mask);
            for &leaf in rest {
                let mut buffer = ctx.acquire(out.len());
                self.volume_masked(ctx, leaf, &mut buffer, v, mask);
                ctx.slots.push(buffer);
            }
        }
        let mut leaves: [&[f32]; MAX_LEAVES] = [&[]; MAX_LEAVES];
        let count = ctx.slots.len() - base;
        for (leaf, buffer) in leaves.iter_mut().zip(&ctx.slots[base..]) {
            *leaf = buffer;
        }
        (fused.kernel)(out, &leaves[..count], &fused.consts);
        while ctx.slots.len() > base {
            #[allow(clippy::expect_used, reason = "one slot was pushed per function above")]
            let buffer = ctx.slots.pop().expect("slot");
            ctx.release(buffer);
        }
    }

    /// Samples a branch that is read where `test(values[i])` holds (within `mask`): not at all
    /// if nowhere, else masked to those points when that saves work (see `Program::maskable`).
    #[allow(clippy::too_many_arguments, reason = "hot path: plain inputs")]
    fn volume_branch(
        &self,
        ctx: &mut SamplerContext,
        op: OpIndex,
        out: &mut [f32],
        v: &DensityVolume,
        mask: Mask<'_>,
        values: &[f32],
        test: impl Fn(f32) -> bool,
    ) {
        if !self.maskable[op as usize] {
            let any = match mask {
                Some(mask) => mask.iter().zip(values).any(|(&m, &x)| m && test(x)),
                None => values.iter().any(|&x| test(x)),
            };
            if any {
                self.volume_masked(ctx, op, out, v, mask);
            }
            return;
        }
        let (chosen, count, needed) = refine(mask, values, test);
        if count == 0 {
            return;
        }
        if count == needed {
            self.volume_masked(ctx, op, out, v, mask);
        } else {
            self.volume_masked(ctx, op, out, v, Some(&chosen));
        }
    }

    /// Samples `left` into `out` and `right` into a scratch buffer, then combines them.
    #[allow(clippy::too_many_arguments, reason = "hot path: plain inputs")]
    fn binary_volume(
        &self,
        ctx: &mut SamplerContext,
        left: OpIndex,
        right: OpIndex,
        out: &mut [f32],
        v: &DensityVolume,
        mask: Mask<'_>,
        f: impl Fn(f32, f32) -> f32,
    ) {
        self.volume_masked(ctx, left, out, v, mask);
        let mut right_buffer = ctx.acquire(out.len());
        self.volume_masked(ctx, right, &mut right_buffer, v, mask);
        for (l, &r) in out.iter_mut().zip(right_buffer.iter()) {
            *l = f(*l, r);
        }
        ctx.release(right_buffer);
    }

    /// Samples `input` into `out`, then maps every value.
    fn unary_volume(
        &self,
        ctx: &mut SamplerContext,
        input: OpIndex,
        out: &mut [f32],
        v: &DensityVolume,
        mask: Mask<'_>,
        f: impl Fn(f32) -> f32,
    ) {
        self.volume_masked(ctx, input, out, v, mask);
        map_in_place(out, f);
    }

    /// `volume_cached` of a cell only the masked-cache root reads, at the points of `mask`:
    /// the cell keeps which points it holds and samples only those it lacks.
    fn volume_cached_masked(
        &self,
        ctx: &mut SamplerContext,
        cell_id: u32,
        input: OpIndex,
        out: &mut [f32],
        v: &DensityVolume,
        mask: &[bool],
    ) {
        let cell = ctx.cell(cell_id);
        if cell.volume == Some(*v) {
            if !cell.partial || mask.iter().zip(&cell.computed).all(|(&m, &c)| !m || c) {
                out.copy_from_slice(&cell.buffer);
                return;
            }
            // Sample the missing points and add them to the cell.
            let missing: Vec<bool> = mask
                .iter()
                .zip(&cell.computed)
                .map(|(&m, &c)| m && !c)
                .collect();
            self.volume_masked(ctx, input, out, v, Some(&missing));
            let cell = ctx.cell(cell_id);
            for (i, &m) in missing.iter().enumerate() {
                if m {
                    cell.buffer[i] = out[i];
                    cell.computed[i] = true;
                }
            }
            out.copy_from_slice(&cell.buffer);
            return;
        }
        self.volume_masked(ctx, input, out, v, Some(mask));
        let cell = ctx.cell(cell_id);
        cell.buffer.clear();
        cell.buffer.extend_from_slice(out);
        cell.computed.clear();
        cell.computed.extend_from_slice(mask);
        cell.volume = Some(*v);
        cell.partial = true;
    }

    /// `SamplerContext.sampleVolumeCached`.
    fn volume_cached(
        &self,
        ctx: &mut SamplerContext,
        cell_id: u32,
        input: OpIndex,
        out: &mut [f32],
        v: &DensityVolume,
    ) {
        if !ctx.caching {
            return self.volume(ctx, input, out, v);
        }
        let cell = ctx.cell(cell_id);
        if cell.volume != Some(*v) || cell.partial {
            cell.volume = None;
            cell.partial = false;
            let mut buffer = std::mem::take(&mut cell.buffer);
            if buffer.len() >= out.len() {
                buffer.truncate(out.len());
            } else {
                buffer.resize(out.len(), 0.0);
            }
            self.volume(ctx, input, &mut buffer, v);
            let cell = ctx.cell(cell_id);
            cell.buffer = buffer;
            cell.volume = Some(*v);
        }
        out.copy_from_slice(&ctx.cells[cell_id as usize].buffer);
    }

    /// `SplineFunction.Sampler.sampleVolume` with a `BufferSplineInput`: each coordinate is
    /// sampled over the whole volume when a point first needs it.
    fn spline_volume(
        &self,
        ctx: &mut SamplerContext,
        spline: &SplineProgram,
        out: &mut [f32],
        v: &DensityVolume,
        mask: Mask<'_>,
    ) {
        let base = ctx.slots.len();
        ctx.slots
            .resize_with(base + spline.coordinates.len(), Scratch::default);
        let len = out.len();
        for (i, value) in out.iter_mut().enumerate() {
            if !needed(mask, i) {
                continue;
            }
            *value = spline.sample(spline.root, &mut |slot| {
                let slot_index = base + slot as usize;
                if ctx.slots[slot_index].is_empty() {
                    let mut buffer = ctx.acquire(len);
                    let coordinate = spline.coordinates[slot as usize];
                    self.volume_masked(ctx, coordinate, &mut buffer, v, mask);
                    ctx.slots[slot_index] = buffer;
                }
                ctx.slots[slot_index][i]
            });
        }
        while ctx.slots.len() > base {
            #[allow(clippy::expect_used, reason = "one slot was pushed per function above")]
            let buffer = ctx.slots.pop().expect("slot");
            ctx.release(buffer);
        }
    }

    /// `InterpolatedFunction.Sampler.sampleVolume`; only the points of `mask` (if any) must be
    /// right.
    fn interpolated_volume(
        &self,
        ctx: &mut SamplerContext,
        cell: &InterpolationCell,
        out: &mut [f32],
        v: &DensityVolume,
        mask: Mask<'_>,
    ) {
        let (xz, y) = (cell.size_xz, cell.size_y);
        if (v.step_x == xz || v.size_x == 1)
            && (v.step_y == y || v.size_y == 1)
            && (v.step_z == xz || v.size_z == 1)
            && floor_mod(v.min_x, xz) == 0
            && floor_mod(v.min_y, y) == 0
            && floor_mod(v.min_z, xz) == 0
        {
            self.volume_masked(ctx, cell.input, out, v, mask);
        } else if v.step_x == 1 && v.step_y == 1 && v.step_z == 1 {
            self.interpolate_block_step(ctx, cell, out, v, mask);
        } else {
            // `sampleWithNonBlockStep`: interpolate every block, then pick the volume's points.
            let block_volume = DensityVolume::new(
                v.size_x * v.step_x,
                v.size_y * v.step_y,
                v.size_z * v.step_z,
                v.min_x,
                v.min_y,
                v.min_z,
            );
            let mut buffer = ctx.acquire(block_volume.len());
            self.interpolate_block_step(ctx, cell, &mut buffer, &block_volume, None);
            for z in 0..v.size_z {
                for x in 0..v.size_x {
                    for y in 0..v.size_y {
                        out[v.index(x, y, z)] =
                            buffer[block_volume.index(x * v.step_x, y * v.step_y, z * v.step_z)];
                    }
                }
            }
            ctx.release(buffer);
        }
    }

    /// `InterpolatedFunction.Sampler.sampleWithBlockStep`: samples the cell corners covering
    /// the volume, then fills each cell. With a mask, only the cells holding a needed point are
    /// filled and only their corners are asked of the input.
    fn interpolate_block_step(
        &self,
        ctx: &mut SamplerContext,
        cell: &InterpolationCell,
        out: &mut [f32],
        v: &DensityVolume,
        mask: Mask<'_>,
    ) {
        let (xz, cy) = (cell.size_xz, cell.size_y);
        let min_cell_x = floor_div(v.min_x, xz);
        let min_cell_y = floor_div(v.min_y, cy);
        let min_cell_z = floor_div(v.min_z, xz);
        let max_cell_x = floor_div(v.max_x(), xz);
        let max_cell_y = floor_div(v.max_y(), cy);
        let max_cell_z = floor_div(v.max_z(), xz);
        let count_x = max_cell_x - min_cell_x + 1;
        let count_y = max_cell_y - min_cell_y + 1;
        let count_z = max_cell_z - min_cell_z + 1;
        let extra = |max: i32, size: i32, count: i32| {
            if floor_mod(max, size) == 0 {
                count
            } else {
                count + 1
            }
        };
        let cells = DensityVolume::with_step(
            extra(v.max_x(), xz, count_x),
            extra(v.max_y(), cy, count_y),
            extra(v.max_z(), xz, count_z),
            min_cell_x * xz,
            min_cell_y * cy,
            min_cell_z * xz,
            xz,
            cy,
            xz,
        );
        let cell_index = |x: i32, y: i32, z: i32| ((z * count_x + x) * count_y + y) as usize;
        // Per cell: whether it holds a needed point (`None`: every cell does).
        let needed = mask.and_then(|mask| {
            let mut needed = vec![false; (count_x * count_y * count_z) as usize];
            // The part of the volume's Y axis inside each cell row.
            let rows: Vec<(usize, usize)> = (0..count_y)
                .map(|cell_y| {
                    let out_y = cells.block_y(cell_y) - v.min_y;
                    let from = out_y.max(0);
                    let to = (out_y + cy).min(v.size_y);
                    (from as usize, to.max(from) as usize)
                })
                .collect();
            for z in 0..v.size_z {
                let cell_z = floor_div(v.block_z(z), xz) - min_cell_z;
                for x in 0..v.size_x {
                    let cell_x = floor_div(v.block_x(x), xz) - min_cell_x;
                    let start = v.index(x, 0, z);
                    let column = &mask[start..start + v.size_y as usize];
                    let cells = &mut needed[cell_index(cell_x, 0, cell_z)..][..count_y as usize];
                    for (cell, &(from, to)) in cells.iter_mut().zip(&rows) {
                        *cell |= match column[from..to].as_chunks::<8>() {
                            // A whole cell row at once (bytes of 0 or 1).
                            ([row], []) => u64::from_ne_bytes(row.map(u8::from)) != 0,
                            _ => column[from..to].contains(&true),
                        };
                    }
                }
            }
            (!needed.iter().all(|&n| n)).then_some(needed)
        });
        let mut corners = ctx.acquire(cells.len());
        let shared = ctx
            .corners
            .as_ref()
            .and_then(|cache| cache.slot(self, cell, &cells));
        match &needed {
            None if shared.is_some() => {
                self.shared_corners(ctx, cell.input, shared, &mut corners, &cells, None);
            }
            None => self.volume(ctx, cell.input, &mut corners, &cells),
            Some(needed) if !needed.contains(&true) => {
                // Nothing to fill; the input is still sampled if someone else may read what
                // it leaves in its cache cells.
                if !self.skippable[cell.input as usize] {
                    self.volume(ctx, cell.input, &mut corners, &cells);
                }
                ctx.release(corners);
                return;
            }
            Some(needed) => {
                let mut corner_mask = vec![false; cells.len()];
                for cell_z in 0..count_z {
                    let next_z = (cell_z + 1).min(cells.size_z - 1);
                    for cell_x in 0..count_x {
                        let next_x = (cell_x + 1).min(cells.size_x - 1);
                        for cell_y in 0..count_y {
                            if !needed[cell_index(cell_x, cell_y, cell_z)] {
                                continue;
                            }
                            let next_y = (cell_y + 1).min(cells.size_y - 1);
                            for (x, z) in [
                                (cell_x, cell_z),
                                (next_x, cell_z),
                                (cell_x, next_z),
                                (next_x, next_z),
                            ] {
                                corner_mask[cells.index(x, cell_y, z)] = true;
                                corner_mask[cells.index(x, next_y, z)] = true;
                            }
                        }
                    }
                }
                if shared.is_some() {
                    self.shared_corners(
                        ctx,
                        cell.input,
                        shared,
                        &mut corners,
                        &cells,
                        Some(&corner_mask),
                    );
                } else {
                    self.volume_masked(ctx, cell.input, &mut corners, &cells, Some(&corner_mask));
                }
            }
        }
        for cell_z in 0..count_z {
            let next_z = (cell_z + 1).min(cells.size_z - 1);
            for cell_x in 0..count_x {
                let next_x = (cell_x + 1).min(cells.size_x - 1);
                let mut v000 = corners[cells.index(cell_x, 0, cell_z)];
                let mut v100 = corners[cells.index(next_x, 0, cell_z)];
                let mut v001 = corners[cells.index(cell_x, 0, next_z)];
                let mut v101 = corners[cells.index(next_x, 0, next_z)];
                for cell_y in 0..count_y {
                    let next_y = (cell_y + 1).min(cells.size_y - 1);
                    let v010 = corners[cells.index(cell_x, next_y, cell_z)];
                    let v110 = corners[cells.index(next_x, next_y, cell_z)];
                    let v011 = corners[cells.index(cell_x, next_y, next_z)];
                    let v111 = corners[cells.index(next_x, next_y, next_z)];
                    if needed
                        .as_ref()
                        .is_none_or(|needed| needed[cell_index(cell_x, cell_y, cell_z)])
                    {
                        fill_cell(
                            cell,
                            out,
                            v,
                            &cells,
                            [cell_x, cell_y, cell_z],
                            [v000, v100, v010, v110, v001, v101, v011, v111],
                        );
                    }
                    v000 = v010;
                    v100 = v110;
                    v001 = v011;
                    v101 = v111;
                }
            }
        }
        ctx.release(corners);
    }
}

impl Program {
    /// The corners `cells` of an interpolation of `input` at the points of `needed` (all
    /// without): from the context's corner cache where a neighbour sampled them, else sampled
    /// (over the smallest box of `cells` holding them), adding those on chunk borders to it.
    fn shared_corners(
        &self,
        ctx: &mut SamplerContext,
        input: OpIndex,
        slot: Option<u32>,
        corners: &mut [f32],
        cells: &DensityVolume,
        needed: Option<&[bool]>,
    ) {
        let (Some(slot), Some(cache)) = (slot, ctx.corners.clone()) else {
            return;
        };
        let rows = cells.size_y as usize;
        let mut missing = vec![false; cells.len()];
        // The box of the missing corners: lowest and highest X, Y and Z.
        let (mut low, mut high) = ([i32::MAX; 3], [i32::MIN; 3]);
        let mut count = 0;
        {
            let kept = cache.lock();
            for z in 0..cells.size_z {
                for x in 0..cells.size_x {
                    let (block_x, block_z) = (cells.block_x(x), cells.block_z(z));
                    let column = on_border(block_x, block_z)
                        .then(|| kept.columns.get(&(slot, block_x, block_z, cells.step_y)))
                        .flatten();
                    let start = cells.index(x, 0, z);
                    for y in 0..rows {
                        let i = start + y;
                        if needed.is_some_and(|needed| !needed[i]) {
                            continue;
                        }
                        let row = column.and_then(|c| {
                            let row = (cells.block_y(y as i32) - c.min_y) / cells.step_y;
                            usize::try_from(row)
                                .ok()
                                .filter(|&r| c.known.get(r) == Some(&true))
                        });
                        if let (Some(row), Some(column)) = (row, column) {
                            corners[i] = column.values[row];
                        } else {
                            missing[i] = true;
                            count += 1;
                            let y = y as i32;
                            low = [low[0].min(x), low[1].min(y), low[2].min(z)];
                            high = [high[0].max(x), high[1].max(y), high[2].max(z)];
                        }
                    }
                }
            }
        }
        if count == 0 {
            return;
        }
        let sub = DensityVolume::with_step(
            high[0] - low[0] + 1,
            high[1] - low[1] + 1,
            high[2] - low[2] + 1,
            cells.block_x(low[0]),
            cells.block_y(low[1]),
            cells.block_z(low[2]),
            cells.step_x,
            cells.step_y,
            cells.step_z,
        );
        let at = |x: i32, y: i32, z: i32| cells.index(x + low[0], y + low[1], z + low[2]);
        let mut fresh = ctx.acquire(sub.len());
        if count == sub.len() {
            self.volume(ctx, input, &mut fresh, &sub);
        } else {
            let mut mask = vec![false; sub.len()];
            for z in 0..sub.size_z {
                for x in 0..sub.size_x {
                    for y in 0..sub.size_y {
                        mask[sub.index(x, y, z)] = missing[at(x, y, z)];
                    }
                }
            }
            self.volume_masked(ctx, input, &mut fresh, &sub, Some(&mask));
        }
        let mut kept = cache.lock();
        let kept = &mut *kept;
        for z in 0..sub.size_z {
            for x in 0..sub.size_x {
                let (block_x, block_z) = (sub.block_x(x), sub.block_z(z));
                for y in 0..sub.size_y {
                    let i = at(x, y, z);
                    if missing[i] {
                        corners[i] = fresh[sub.index(x, y, z)];
                    }
                }
                if !on_border(block_x, block_z) || !(0..sub.size_y).any(|y| missing[at(x, y, z)]) {
                    continue;
                }
                let key = (slot, block_x, block_z, sub.step_y);
                let column = kept.columns.entry(key).or_insert_with(|| {
                    kept.order.push_back(key);
                    CornerColumn {
                        min_y: sub.min_y,
                        values: Vec::new(),
                        known: Vec::new(),
                    }
                });
                if sub.min_y < column.min_y {
                    // Rows below the kept ones: move those up.
                    let shift = ((column.min_y - sub.min_y) / sub.step_y) as usize;
                    column.values.splice(0..0, std::iter::repeat_n(0.0, shift));
                    column.known.splice(0..0, std::iter::repeat_n(false, shift));
                    column.min_y = sub.min_y;
                }
                let first = ((sub.min_y - column.min_y) / sub.step_y) as usize;
                let end = first + sub.size_y as usize;
                if end > column.values.len() {
                    column.values.resize(end, 0.0);
                    column.known.resize(end, false);
                }
                for y in 0..sub.size_y {
                    if missing[at(x, y, z)] {
                        column.values[first + y as usize] = fresh[sub.index(x, y, z)];
                        column.known[first + y as usize] = true;
                    }
                }
            }
        }
        while kept.columns.len() > cache.capacity {
            let Some(oldest) = kept.order.pop_front() else {
                break;
            };
            kept.columns.remove(&oldest);
        }
        ctx.release(fresh);
    }
}

/// The parameters of an [`Op::Interpolated`].
pub(super) struct InterpolationCell {
    pub(super) input: OpIndex,
    pub(super) size_xz: i32,
    pub(super) size_y: i32,
    size_xz_inv: f32,
    size_y_inv: f32,
}

/// `InterpolatedFunction.Sampler.fillCell`: the part of one cell inside the output volume,
/// interpolated in Z, then X, then stepped along Y (`value += valueStep`).
fn fill_cell(
    cell: &InterpolationCell,
    out: &mut [f32],
    v: &DensityVolume,
    cells: &DensityVolume,
    [cell_x, cell_y, cell_z]: [i32; 3],
    [v000, v100, v010, v110, v001, v101, v011, v111]: [f32; 8],
) {
    let out_x = cells.block_x(cell_x) - v.min_x;
    let out_y = cells.block_y(cell_y) - v.min_y;
    let out_z = cells.block_z(cell_z) - v.min_z;
    let x0 = 0.max(-out_x);
    let y0 = 0.max(-out_y);
    let z0 = 0.max(-out_z);
    let x1 = cell.size_xz.min(v.size_x - out_x) - 1;
    let y1 = cell.size_y.min(v.size_y - out_y) - 1;
    let z1 = cell.size_xz.min(v.size_z - out_z) - 1;
    if y1 < y0 {
        return;
    }
    let rows = (y1 - y0 + 1) as usize;
    let size_y = v.size_y as usize;
    for z in z0..=z1 {
        let output_z = out_z + z;
        let alpha_z = z as f32 * cell.size_xz_inv;
        let v00 = lerp_f(alpha_z, v000, v001);
        let v01 = lerp_f(alpha_z, v010, v011);
        let v10 = lerp_f(alpha_z, v100, v101);
        let v11 = lerp_f(alpha_z, v110, v111);
        // The first value and the step of one column.
        let column = |x: i32| {
            let alpha_x = x as f32 * cell.size_xz_inv;
            let v0 = lerp_f(alpha_x, v00, v10);
            let v1 = lerp_f(alpha_x, v01, v11);
            let step = (v1 - v0) * cell.size_y_inv;
            (v0 + step * y0 as f32, step)
        };
        let mut x = x0;
        // Four neighbouring columns at a time: each column is its own chain of additions, so
        // four chains advance together.
        while x + 3 <= x1 {
            let lanes = [column(x), column(x + 1), column(x + 2), column(x + 3)];
            let mut values = lanes.map(|(value, _)| value);
            let steps = lanes.map(|(_, step)| step);
            let start = v.index(out_x + x, out_y + y0, output_z);
            let mut columns = out[start..start + 3 * size_y + rows].chunks_mut(size_y);
            #[allow(
                clippy::expect_used,
                reason = "the iterator yields exactly the four corner columns"
            )]
            let mut next = || columns.next().expect("four columns");
            let (a, b, c, d) = (next(), next(), next(), next());
            let (a, b, c, d) = (
                &mut a[..rows],
                &mut b[..rows],
                &mut c[..rows],
                &mut d[..rows],
            );
            fill_four_columns(&mut values, steps, [a, b, c, d]);
            x += 4;
        }
        while x <= x1 {
            let (mut value, step) = column(x);
            let start = v.index(out_x + x, out_y + y0, output_z);
            for slot in &mut out[start..start + rows] {
                *slot = value;
                value += step;
            }
            x += 1;
        }
    }
}

/// Writes four columns of `fill_cell` (`rows` values each, as many as every column holds):
/// each lane is one column's chain `value += step`, started at `values`, which are left at the
/// values after the last row.
#[inline(always)]
fn fill_four_columns(values: &mut [f32; 4], steps: [f32; 4], columns: [&mut [f32]; 4]) {
    let rows = columns[0].len();
    let [a, b, c, d] = columns;
    let (b, c, d) = (&mut b[..rows], &mut c[..rows], &mut d[..rows]);
    let mut row = 0;
    #[cfg(target_arch = "x86_64")]
    {
        use std::arch::x86_64::{
            _mm_add_ps, _mm_loadu_ps, _mm_movehl_ps, _mm_movelh_ps, _mm_storeu_ps, _mm_unpackhi_ps,
            _mm_unpacklo_ps,
        };
        // SAFETY: SSE is part of every x86-64 target; every store writes rows `row..row + 4`
        // of a column, and `row + 4 <= rows`, the length of each.
        unsafe {
            let step = _mm_loadu_ps(steps.as_ptr());
            let mut value = _mm_loadu_ps(values.as_ptr());
            while row + 4 <= rows {
                // Four rows of the four lanes, then transposed into four rows of each column.
                let r0 = value;
                let r1 = _mm_add_ps(r0, step);
                let r2 = _mm_add_ps(r1, step);
                let r3 = _mm_add_ps(r2, step);
                value = _mm_add_ps(r3, step);
                let t0 = _mm_unpacklo_ps(r0, r1);
                let t1 = _mm_unpacklo_ps(r2, r3);
                let t2 = _mm_unpackhi_ps(r0, r1);
                let t3 = _mm_unpackhi_ps(r2, r3);
                _mm_storeu_ps(a.as_mut_ptr().add(row), _mm_movelh_ps(t0, t1));
                _mm_storeu_ps(b.as_mut_ptr().add(row), _mm_movehl_ps(t1, t0));
                _mm_storeu_ps(c.as_mut_ptr().add(row), _mm_movelh_ps(t2, t3));
                _mm_storeu_ps(d.as_mut_ptr().add(row), _mm_movehl_ps(t3, t2));
                row += 4;
            }
            *values = std::mem::transmute::<std::arch::x86_64::__m128, [f32; 4]>(value);
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        use std::arch::aarch64::{
            vaddq_f32, vld1q_f32, vreinterpretq_f32_f64, vreinterpretq_f64_f32, vst1q_f32,
            vzip1q_f32, vzip1q_f64, vzip2q_f32, vzip2q_f64,
        };
        // SAFETY: NEON is part of every aarch64 target; every store writes rows `row..row + 4`
        // of a column, and `row + 4 <= rows`, the length of each.
        unsafe {
            let step = vld1q_f32(steps.as_ptr());
            let mut value = vld1q_f32(values.as_ptr());
            while row + 4 <= rows {
                // Four rows of the four lanes, then transposed into four rows of each column.
                let r0 = value;
                let r1 = vaddq_f32(r0, step);
                let r2 = vaddq_f32(r1, step);
                let r3 = vaddq_f32(r2, step);
                value = vaddq_f32(r3, step);
                let t0 = vreinterpretq_f64_f32(vzip1q_f32(r0, r1));
                let t1 = vreinterpretq_f64_f32(vzip1q_f32(r2, r3));
                let t2 = vreinterpretq_f64_f32(vzip2q_f32(r0, r1));
                let t3 = vreinterpretq_f64_f32(vzip2q_f32(r2, r3));
                vst1q_f32(
                    a.as_mut_ptr().add(row),
                    vreinterpretq_f32_f64(vzip1q_f64(t0, t1)),
                );
                vst1q_f32(
                    b.as_mut_ptr().add(row),
                    vreinterpretq_f32_f64(vzip2q_f64(t0, t1)),
                );
                vst1q_f32(
                    c.as_mut_ptr().add(row),
                    vreinterpretq_f32_f64(vzip1q_f64(t2, t3)),
                );
                vst1q_f32(
                    d.as_mut_ptr().add(row),
                    vreinterpretq_f32_f64(vzip2q_f64(t2, t3)),
                );
                row += 4;
            }
            vst1q_f32(values.as_mut_ptr(), value);
        }
    }
    for row in row..rows {
        a[row] = values[0];
        b[row] = values[1];
        c[row] = values[2];
        d[row] = values[3];
        for (value, step) in values.iter_mut().zip(steps) {
            *value += step;
        }
    }
}

/// `RoundFunction.Sampler.apply(input, multiple)`.
#[inline]
pub(super) fn round_multiple(
    mode: super::super::function::RoundMode,
    input: f32,
    multiple: f32,
) -> f32 {
    if multiple == 0.0 {
        input
    } else {
        mode.round_to_integer(input / multiple) * multiple
    }
}
