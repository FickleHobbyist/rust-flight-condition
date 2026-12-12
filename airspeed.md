# CAS to TAS
**Impact pressure from true airspeed**\
Only valid when $V<a$ (i.e., $M<1$).
$$
\begin{equation}
q_c = p \left[
\left(1 + \frac{\gamma - 1}{2\gamma}\frac{\rho}{p}V^2\right)^{\frac{\gamma}{\gamma - 1}} - 1
\right]
\end{equation}
$$

**Impact pressure from calibrated airspeed**\
Only valid when $V<a$ (i.e., $M<1$).
$$
\begin{equation}
q_c = p_0 \left[
\left(1 + \frac{\gamma - 1}{2\gamma}\frac{\rho_0}{p_0}V_c^2\right)^{\frac{\gamma}{\gamma - 1}} - 1
\right]
\end{equation}
$$

**True airspeed from calibrated airspeed**\
Find root where the following is satisfied:
$$
p \left[
\left(1 + \frac{\gamma - 1}{2\gamma}\frac{\rho}{p}V^2\right)^{\frac{\gamma}{\gamma - 1}} - 1
\right] = p_0 \left[
\left(1 + \frac{\gamma - 1}{2\gamma}\frac{\rho_0}{p_0}V_c^2\right)^{\frac{\gamma}{\gamma - 1}} - 1
\right]
$$

# References
* [NACA-TR-837: Standard nomenclature for airspeeds with tables and charts for use in calculation of airspeed](https://ntrs.nasa.gov/api/citations/19930091914/downloads/19930091914.pdf)
* [NASA Reference Publication 1046: Measurement of Aircraft Speed and Altitude](https://ntrs.nasa.gov/api/citations/19800015804/downloads/19800015804.pdf)