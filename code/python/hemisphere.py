"""A deterministic study of two hemisphere proposals, per unit solid angle."""
from math import cos, pi, sin, sqrt


def direction(u, v, cosine_weighted):
    assert 0.0 < u < 1.0 and 0.0 <= v < 1.0
    z = sqrt(u) if cosine_weighted else u
    r = sqrt(1.0 - z*z)
    phi = 2.0*pi*v
    pdf = z/pi if cosine_weighted else 1.0/(2.0*pi)
    return (r*cos(phi), r*sin(phi), z), pdf


def main():
    n = 4096
    totals = [[0.0] * 4 for _ in range(2)]
    moment = 0.0
    for i in range(n):
        u = (i+0.5)/n
        v = ((i*1597) % n)/n
        for mode in range(2):
            (x, y, z), pdf = direction(u, v, bool(mode))
            assert z > 0.0 and pdf > 0.0 and abs(x*x+y*y+z*z-1.0) < 1e-12
            assert abs((z*z if mode else z) - u) < 1e-12
            if mode:
                moment += z/n
            for k in range(1, 5):
                contribution = z**k/pdf
                totals[mode][k-1] += contribution/n
                if mode and k == 1:
                    assert abs(contribution-pi) < 1e-12
    for row in totals:
        for k, estimate in enumerate(row, start=1):
            assert abs(estimate - 2.0*pi/(k+1)) < 2e-4, (k, estimate)
    assert abs(moment-2.0/3.0) < 1e-5
    print("8192 directions; eight analytic integrals and cosine moment passed")


if __name__ == "__main__":
    main()
