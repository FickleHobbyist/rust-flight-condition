# TODO:
- [ ] Handle supersonic impact pressure
- [ ] Update CAS to TAS routine to use appropriate derivative for step calculation when supersonic

# Impact pressure from true airspeed
## Subsonic
For $V < a$ (i.e., $M < 1$), 
```math
q_c = p \left[
\left(1 + \frac{\gamma - 1}{2\gamma}\frac{\rho}{p}V^2\right)^{\frac{\gamma}{\gamma - 1}} - 1
\right]
```
and
```math
\frac{\partial q_c}{\partial V} = \rho V \left( \frac{0.5 \rho V^2 (\gamma-1)}{p \gamma}+1\right)^{\frac{\gamma}{\gamma-1}-1}
```
## Supersonic
For $V \ge a$ (i.e., $M \ge 1$),
```math
q_c = \frac{1+\gamma}{2}\left(\frac{V}{a}\right)^2p\left[\frac{(\gamma+1)^2}{4\gamma-2(\gamma-1)(\frac{a}{V})^2}\right]^\frac{1}{\gamma-1}-p
```
and
```math
\frac{\partial q_c}{\partial V} = 
\frac{V p (\gamma+1)^{\frac{2}{\gamma-1}+1}}{a^2 \left( 4 \gamma-\frac{2 a^2 (\gamma-1)}{V^2}\right) ^{\frac{1}{\gamma-1}}}-
\frac{2 p (\gamma+1)^{\frac{2}{\gamma-1}+1} \left( 4 \gamma-\frac{2 a^2 (\gamma-1)}{V^2}\right) ^{-\left( \frac{1}{\gamma-1}\right) -1}}{V}
```

# Impact pressure from calibrated airspeed
## Subsonic
For $V<a$ (i.e., $M<1$).
```math
q_c = p_0 \left[
\left(1 + \frac{\gamma - 1}{2\gamma}\frac{\rho_0}{p_0}V_c^2\right)^{\frac{\gamma}{\gamma - 1}} - 1
\right]
```

## Supersonic
For $V \ge a$ (i.e., $M \ge 1$),
```math
q_c = \frac{1+\gamma}{2}\left(\frac{V_c}{a_0}\right)^2p_0\left[\frac{(\gamma+1)^2}{4\gamma-2(\gamma-1)(\frac{a_0}{V_c})^2}\right]^\frac{1}{\gamma-1}-p_0
```

# Compute TAS from CAS
Find root where the following is satisfied:

## Subsonic
```math
p \left[
\left(1 + \frac{\gamma - 1}{2\gamma}\frac{\rho}{p}V^2\right)^{\frac{\gamma}{\gamma - 1}} - 1
\right] = p_0 \left[
\left(1 + \frac{\gamma - 1}{2\gamma}\frac{\rho_0}{p_0}V_c^2\right)^{\frac{\gamma}{\gamma - 1}} - 1
\right]
```

## Supersonic
```math
\frac{1+\gamma}{2}\left(\frac{V}{a}\right)^2p\left[\frac{(\gamma+1)^2}{4\gamma-2(\gamma-1)(\frac{a}{V})^2}\right]^\frac{1}{\gamma-1}-p = \frac{1+\gamma}{2}\left(\frac{V_c}{a_0}\right)^2p_0\left[\frac{(\gamma+1)^2}{4\gamma-2(\gamma-1)(\frac{a_0}{V_c})^2}\right]^\frac{1}{\gamma-1}-p_0
```

# Mach from impact pressure
## Subsonic
```math
M = \sqrt{\frac{2}{\gamma-1}\left[\left(\frac{qc}{p}+1\right)^\frac{\gamma-1}{\gamma}-1\right]}
```
## Supersonic
Requires iterative solver. Reasonable convergence (e.g., $`\Delta M < 10^{-4}`$) can be had via fixed point iteration, using the value of M from the subsonic equation as the initial guess.
```math
\frac{qc}{p}=\frac{M^{\frac{2}{\gamma-1}+2} (\gamma+1)^{\frac{2}{\gamma-1}+1}}{2 \left[4 M^2 \gamma-2 (\gamma-1)\right]^{\frac{1}{\gamma-1}}}-1
```
```math
M = \left[\frac{(2 qc+2 p) \left[(4 M^2-2) \gamma+2\right]^{\frac{1}{\gamma-1}}}{p (\gamma+1)^{\frac{\gamma+1}{\gamma-1}}}\right]^\frac{\gamma-1}{2\gamma}
```

# References
* [NACA-TR-837: Standard nomenclature for airspeeds with tables and charts for use in calculation of airspeed](https://ntrs.nasa.gov/api/citations/19930091914/downloads/19930091914.pdf)
* [NASA Reference Publication 1046: Measurement of Aircraft Speed and Altitude](https://ntrs.nasa.gov/api/citations/19800015804/downloads/19800015804.pdf)