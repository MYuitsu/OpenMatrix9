// SPDX-License-Identifier: LGPL-2.1-or-later
//! Arc-length stations shared by Object on Curve preview and commit.
use super::Selected;

pub(super) struct Layout {
    pub len: f64,
    pub wrap: bool,
    pub first: f64,
    pub last: f64,
    pub mirror: bool,
    pub limit: usize,
}

impl Layout {
    pub fn fraction(&self, index: usize, n: usize) -> f64 {
        let t = index as f64 / n.saturating_sub(1).max(1) as f64;
        if self.mirror {
            1. - (2. * t - 1.).abs()
        } else {
            t
        }
    }

    pub fn stations(
        &self,
        mode: &str,
        count: usize,
        spacing: f64,
        taper: bool,
        sources: &[&Selected],
    ) -> Result<Vec<f64>, &'static str> {
        let budget = "check range, spacing and number of copies";
        if self.limit == 0 || !(self.first > 0. && self.last > 0.) {
            return Err(budget);
        }
        if mode == "count" {
            if count == 0 || count > self.limit {
                return Err(budget);
            }
            if count == 1 {
                return Ok(vec![if self.wrap { 0. } else { self.len / 2. }]);
            }
            let steps = if self.wrap { count } else { count - 1 };
            return Ok((0..count)
                .map(|i| self.len * i as f64 / steps as f64)
                .collect());
        }

        // Gem Size uses the source's X extent along the tangent at unit scale.
        let pitch = match mode {
            "gem_size" => {
                let [item] = sources else {
                    return Err("Gem Size requires one source");
                };
                item.bbox[1][0] - item.bbox[0][0]
            }
            "spacing" | "fixed" => spacing,
            _ => return Err("unknown layout mode"),
        };
        if !pitch.is_finite() || pitch <= 0. {
            return Err(budget);
        }
        let gap = |i: usize, n: usize| {
            if !taper && mode != "gem_size" {
                return pitch;
            }
            let factor = |j| self.first + (self.last - self.first) * self.fraction(j, n);
            let average = (factor(i) + factor((i + 1) % n)) * 0.5;
            if mode == "spacing" {
                pitch * average / self.first.min(self.last)
            } else {
                pitch * average
            }
        };
        // Reserve the closing gap on a full loop. Never allocate an unbounded
        // vector for a tiny pitch and never put a second copy on the seam.
        // Sum the trapezoids exactly. With mirroring, odd counts sample the
        // peak and even counts straddle it, so solve both parities together.
        let span = |n: usize| {
            let steps = (n - 1) as f64;
            let gaps = steps + if self.wrap { 1. } else { 0. };
            if !taper && mode != "gem_size" {
                return pitch * gaps;
            }
            let weight = if self.mirror {
                (steps * steps / 4.).floor() * 2. / steps
            } else {
                gaps * 0.5
            };
            let width = (gaps - weight) * self.first + weight * self.last;
            pitch * width
                / if mode == "spacing" {
                    self.first.min(self.last)
                } else {
                    1.
                }
        };
        let n = (2..=self.limit + 2)
            .rev()
            .find(|&n| span(n) <= self.len + 1e-9)
            .unwrap_or(1);
        if n > self.limit {
            return Err(budget);
        }
        let stretch = if mode == "spacing" && n > 1 {
            self.len / span(n)
        } else {
            1.
        };
        let mut stations = Vec::with_capacity(n);
        stations.push(0.);
        for i in 1..n {
            stations.push(stations[i - 1] + gap(i - 1, n) * stretch);
        }
        Ok(stations)
    }
}
