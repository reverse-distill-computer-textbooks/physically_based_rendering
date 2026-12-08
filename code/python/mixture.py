"""Two invertible proposals for the same integral on [0, 1]."""
from math import sqrt


def density(x, technique):
    return 2.0*x if technique == 0 else 2.0*(1.0-x)


def sample(u, technique):
    assert 0.0 < u < 1.0
    # Rationalize 1-sqrt(1-u) to avoid cancellation near zero.
    return sqrt(u) if technique == 0 else u/(1.0+sqrt(1.0-u))


def contribution(x, share):
    assert 0.0 < share < 1.0
    mix = share*density(x, 0) + (1.0-share)*density(x, 1)
    return (x*x + (1.0-x)**4)/mix


def main():
    n = 16384
    for share in (0.125, 0.5, 0.875):
        estimate = 0.0
        for tech, alpha in enumerate((share, 1.0-share)):
            for i in range(n):
                u = (i+0.5)/n
                x = sample(u, tech)
                cdf = x*x if tech == 0 else x*(2.0-x)
                assert 0.0 < x < 1.0 and abs(cdf-u) < 1e-12
                if share == 0.5:
                    assert abs(0.5*(density(x, 0)+density(x, 1))-1.0) < 1e-12
                estimate += alpha*contribution(x, share)/n
        assert abs(estimate - 8.0/15.0) < 8e-6, (share, estimate)
        assert all(contribution(x, share) > 0.0 for x in (0.0, 1.0))
    print("98304 weighted samples; three mixture estimates and endpoint support passed")


if __name__ == "__main__":
    main()
