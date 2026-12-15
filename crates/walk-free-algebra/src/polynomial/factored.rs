use super::{add_mod, for_orders, multiply_reduced, Polynomial, TableData};
use crate::{Error, Result};
use std::collections::{BTreeMap, BTreeSet};

struct Axis {
    width: usize,
    orders: usize,
    kernels: Vec<i128>,
}

impl Axis {
    fn new(width: usize, base: usize, precision: u32, modulus: i128) -> Result<Self> {
        let orders = width.min(precision as usize);
        let mut kernels = zeros(base * orders * width, Error::TensorBudget)?;
        for (center, kernel) in kernels.chunks_exact_mut(orders * width).enumerate() {
            kernel[0] = 1;
            for degree in 1..width {
                for order in 0..orders.min(degree + 1) {
                    let previous = order * width + degree - 1;
                    let constant = multiply_reduced(kernel[previous], center as i128, modulus);
                    let linear = if order == 0 {
                        0
                    } else {
                        kernel[previous - width]
                    };
                    kernel[previous + 1] = add_mod(constant, linear, modulus);
                }
            }
        }
        Ok(Self {
            width,
            orders,
            kernels,
        })
    }
}

struct Transform<'a> {
    base: usize,
    modulus: i128,
    axes: &'a [Axis],
    order_index: &'a BTreeMap<&'a [u32], usize>,
}

impl Transform<'_> {
    fn fill(
        &self,
        coefficients: &[i128],
        remaining: u32,
        alpha: &mut Vec<u32>,
        center_index: usize,
        table: &mut [i128],
    ) -> Result<()> {
        let Some(axis) = self.axes.get(alpha.len()) else {
            if let Some(&order) = self.order_index.get(alpha.as_slice()) {
                table[center_index * self.order_index.len() + order] = coefficients[0];
            }
            return Ok(());
        };

        let width = axis.width;
        let tail = coefficients.len() / width;
        let mut next = zeros(tail, Error::TensorBudget)?;
        for (center, kernel) in axis.kernels.chunks_exact(axis.orders * width).enumerate() {
            for (order, factors) in kernel
                .chunks_exact(width)
                .take(remaining as usize + 1)
                .enumerate()
            {
                next.fill(0);
                for (&factor, slice) in factors.iter().zip(coefficients.chunks_exact(tail)) {
                    if factor != 0 {
                        for (acc, &value) in next.iter_mut().zip(slice) {
                            *acc = add_mod(
                                *acc,
                                multiply_reduced(factor, value, self.modulus),
                                self.modulus,
                            );
                        }
                    }
                }
                alpha.push(order as u32);
                self.fill(
                    &next,
                    remaining - order as u32,
                    alpha,
                    center_index * self.base + center,
                    table,
                )?;
                alpha.pop();
            }
        }
        Ok(())
    }
}

fn zeros(size: usize, error: Error) -> Result<Vec<i128>> {
    let mut values = Vec::new();
    values.try_reserve_exact(size).map_err(|_| error)?;
    values.resize(size, 0);
    Ok(values)
}

pub(super) fn build_tables(
    polynomial: &Polynomial,
    bases: &[usize],
    sizes: &[usize],
    moduli: &[i128],
    precision: u32,
    budget: usize,
) -> Result<TableData> {
    if polynomial.terms.is_empty() {
        return Ok((Vec::new(), bases.iter().map(|_| Vec::new()).collect()));
    }

    let mut widths = vec![1; polynomial.dimension];
    for (exponents, _) in &polynomial.terms {
        for (width, &exponent) in widths.iter_mut().zip(exponents) {
            let needed = (exponent as usize)
                .checked_add(1)
                .ok_or(Error::TensorBudget)?;
            *width = (*width).max(needed);
        }
    }
    let mut tensor = 1usize;
    let mut coefficient_slots = 1usize;
    let mut kernel_slots = 0usize;
    for &width in widths.iter().rev() {
        tensor = tensor.checked_mul(width).ok_or(Error::TensorBudget)?;
        coefficient_slots = coefficient_slots
            .checked_add(tensor)
            .ok_or(Error::TensorBudget)?;
        let kernel = width
            .checked_mul(width.min(precision as usize))
            .ok_or(Error::TensorBudget)?;
        kernel_slots = kernel_slots
            .checked_add(kernel)
            .ok_or(Error::TensorBudget)?;
    }
    coefficient_slots = coefficient_slots
        .checked_add(tensor)
        .ok_or(Error::TensorBudget)?;
    let largest_base = bases.iter().copied().max().ok_or(Error::InvalidModulus)?;
    if kernel_slots
        .checked_mul(largest_base)
        .and_then(|n| n.checked_add(coefficient_slots))
        .is_none_or(|slots| slots > budget)
    {
        return Err(Error::TensorBudget);
    }

    let mut orders = BTreeSet::new();
    let mut coefficients = zeros(tensor, Error::TensorBudget)?;
    for (exponents, coefficient) in &polynomial.terms {
        let index = exponents
            .iter()
            .zip(&widths)
            .fold(0, |index, (&degree, &width)| {
                index * width + degree as usize
            });
        coefficients[index] = *coefficient;
        for_orders(exponents, precision - 1, &mut Vec::new(), &mut |alpha| {
            orders.insert(alpha.to_vec());
            Ok(())
        })?;
    }
    let orders: Vec<_> = orders.into_iter().collect();
    let order_index = orders
        .iter()
        .enumerate()
        .map(|(i, order)| (order.as_slice(), i))
        .collect();
    let mut tables = Vec::with_capacity(bases.len());
    for ((&base, &size), &modulus) in bases.iter().zip(sizes).zip(moduli) {
        let axes = widths
            .iter()
            .map(|&width| Axis::new(width, base, precision, modulus))
            .collect::<Result<Vec<_>>>()?;
        // The original tensor remains available for the other CRT factors.
        let reduced = coefficients
            .iter()
            .map(|c| c.rem_euclid(modulus))
            .collect::<Vec<_>>();
        let mut table = zeros(
            size.checked_mul(orders.len()).ok_or(Error::Overflow)?,
            Error::CenterBudget,
        )?;
        let transform = Transform {
            base,
            modulus,
            axes: &axes,
            order_index: &order_index,
        };
        transform.fill(
            &reduced,
            precision - 1,
            &mut Vec::with_capacity(widths.len()),
            0,
            &mut table,
        )?;
        tables.push(table);
    }
    Ok((orders, tables))
}
