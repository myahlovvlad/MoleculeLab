"""PySCF reference for the fixed-geometry, spherical STO-3G RHF cases."""

import hashlib
import importlib.metadata
import json
import platform
from contextlib import contextmanager
from pathlib import Path


LOCK = Path(__file__).with_name("requirements-pyscf.txt")
VERSION = "2.15.0"
SCHEMA = "moleculelab.rhf.result.v1"
UNITS = {"energy": "Eh", "distance": "bohr"}
GRADIENT_TOLERANCE = 1e-10
SYMBOLS = {1: "H", 2: "He"}


class ReferenceUnavailable(Exception):
    pass


class ReferenceContractError(Exception):
    pass


def _sha256(path):
    with Path(path).open("rb") as contents:
        return hashlib.file_digest(contents, "sha256").hexdigest()


def _basis(gto):
    bundled = Path(gto.basis.__file__).with_name("sto-3g.dat")
    return {symbol: gto.basis.load(str(bundled), symbol, optimize=False) for symbol in SYMBOLS.values()}


@contextmanager
def _single_thread(lib):
    from threadpoolctl import ThreadpoolController

    controller = ThreadpoolController()
    with lib.with_omp_threads(1), controller.limit(limits=1):
        pools = controller.info()
        if (
            lib.num_threads() != 1
            or not any(pool["user_api"] == "blas" for pool in pools)
            or any(pool["num_threads"] != 1 for pool in pools)
        ):
            raise ReferenceUnavailable("Could not verify a single-threaded PySCF and BLAS runtime")
        yield pools


def _build_backend(package):
    dependencies = package.show_config(mode="dicts")["Build Dependencies"]
    return {
        name: {
            key: dependencies[name][key]
            for key in ("name", "version", "openblas configuration")
            if key in dependencies[name]
        }
        for name in ("blas", "lapack")
    }


def discover():
    """Load and identify the optional live reference and its numerical runtime."""
    packages = {}
    try:
        for pin in LOCK.read_text(encoding="utf-8").splitlines():
            if not pin or pin.startswith("#"):
                continue
            package, expected = pin.split("==")
            installed = importlib.metadata.version(package)
            if installed != expected:
                raise ReferenceUnavailable(f"Expected {package} {expected}, found {installed}")
            packages[package] = installed

        import numpy
        import pyscf
        import scipy
        from pyscf import gto, lib
        from pyscf.gto import moleintor
        from pyscf.lib import numpy_helper
        from pyscf.scf import _vhf

        if pyscf.__version__ != VERSION or packages["pyscf"] != VERSION:
            raise ReferenceUnavailable(f"Unexpected PySCF runtime {pyscf.__version__}")
        if not gto.mole.NORMALIZE_GTO:
            raise ReferenceUnavailable("PySCF GTO normalization must be enabled")

        with _single_thread(lib) as pools:
            libraries = []
            for pool in pools:
                path = Path(pool["filepath"])
                libraries.append({
                    **{key: value for key, value in pool.items() if key != "filepath"},
                    "file": path.name,
                    "sha256": _sha256(path),
                })

            binary_paths = [moleintor.libcgto._name, _vhf.libcvhf._name, numpy_helper._np_helper._name]
            distribution = importlib.metadata.distribution("pyscf")
            binary_paths.extend(
                distribution.locate_file(path)
                for path in distribution.files or ()
                if path.name.startswith("libcint.")
            )
            return {
                "id": "pyscf",
                "version": VERSION,
                "environment": {
                    "packages": packages,
                    "runtime_version": pyscf.__version__,
                    "python": platform.python_version(),
                    "python_implementation": platform.python_implementation(),
                    "system": platform.system(),
                    "system_release": platform.release(),
                    "system_version": platform.version(),
                    "architecture": platform.machine(),
                    "backend": "CPU",
                    "threads": lib.num_threads(),
                    "blas_libraries": sorted(libraries, key=lambda item: (item["file"], item["sha256"])),
                    "blas_lapack_build": {"numpy": _build_backend(numpy), "scipy": _build_backend(scipy)},
                    "binary_sha256": {Path(path).name: _sha256(path) for path in binary_paths},
                    "basis_table_sha256": _sha256(Path(gto.basis.__file__).with_name("sto-3g.dat")),
                    "basis_sha256": hashlib.sha256(
                        json.dumps(_basis(gto), sort_keys=True, separators=(",", ":")).encode("ascii")
                    ).hexdigest(),
                    "lock_sha256": _sha256(LOCK),
                    "scf": {
                        "init_guess": "1e",
                        "orbital_gradient_tolerance_Eh": GRADIENT_TOLERANCE,
                        "diis_space": 8,
                        "diis_start_cycle": 1,
                        "extra_convergence_cycle": False,
                    },
                },
            }
    except (ImportError, OSError) as exc:
        raise ReferenceUnavailable(f"PySCF environment could not be loaded: {exc}") from exc


def calculate(request):
    """Evaluate a validated reference request in PySCF's own AO and SCF conventions."""
    import numpy
    from pyscf import gto, lib, scf

    expected_settings = {
        "coordinates_unit": "bohr",
        "multiplicity": 1,
        "electronic_state": "closed_shell_ground",
        "method": "RHF",
        "basis": "STO-3G",
        "basis_revision": "sto-3g-h-he-1s.v1",
        "basis_convention": "spherical",
        "integral_convention": "chemist_ijkl",
        "precision": "float64",
    }
    if any(request[key] != expected for key, expected in expected_settings.items()):
        raise ReferenceContractError("Unsupported PySCF reference request settings")

    elements, coordinates = zip(*request["geometry"])
    atoms = [(SYMBOLS[element], xyz) for element, xyz in zip(elements, coordinates)]
    with _single_thread(lib):
        mol = gto.M(
            atom=atoms, unit="Bohr", charge=request["charge"], spin=0,
            basis=_basis(gto), cart=False, symmetry=False, verbose=0,
        )
        ao_labels = mol.ao_labels(fmt=False)
        expected_labels = [(index, symbol, "1s", "") for index, (symbol, _) in enumerate(atoms)]
        if (
            mol.charge != request["charge"]
            or mol.spin != 0
            or mol.nelec != (request["electron_count"] // 2,) * 2
            or mol.nelectron != request["electron_count"]
            or mol.cart
            or not numpy.array_equal(mol.atom_charges(), elements)
            or not numpy.array_equal(mol.atom_coords(unit="Bohr"), coordinates)
            or ao_labels != expected_labels
        ):
            raise ReferenceContractError("PySCF changed the requested molecule, basis convention, or AO order")

        mf = scf.RHF(mol)
        mf.chkfile = None
        mf.init_guess = "1e"
        mf.max_cycle = request["scf"]["max_cycles"]
        mf.conv_tol = request["scf"]["energy_tol_Eh"]
        # PySCF requires both the requested energy threshold and its orbital gradient norm.
        # Its optional final cycle relaxes these checks and would exceed the reported cycle count.
        mf.conv_tol_grad = GRADIENT_TOLERANCE
        mf.conv_check = False
        mf.diis = True
        mf.diis_space = 8
        mf.diis_start_cycle = 1
        mf.damp = 0.0
        mf.level_shift = 0.0
        mf.direct_scf = False
        mf.kernel()

        result = {
            "schema": SCHEMA,
            "status": "OK" if mf.converged else "NON_CONVERGENCE",
            "input": request,
            "ao_labels": [[index, label] for index, _, label, _ in ao_labels],
            "units": UNITS,
            "iterations": int(mf.cycles),
        }
        if not mf.converged:
            return result

        overlap = mf.get_ovlp()
        h_core = mf.get_hcore()
        density = mf.make_rdm1()
        potential = mf.get_veff(mol, density)
        fock = mf.get_fock(h1e=h_core, s1e=overlap, vhf=potential, dm=density)
        arrays = {
            "S": overlap,
            "T": mol.intor("int1e_kin_sph"),
            "V": mol.intor("int1e_nuc_sph"),
            "H_core": h_core,
            "ERI": mol.intor("int2e_sph", aosym="s1").ravel(order="C"),
            "P": density,
            "F": fock,
            "C": mf.mo_coeff,
            "orbital_energies": mf.mo_energy,
            "occupations": mf.mo_occ,
        }
        if any(array.dtype != numpy.float64 or not numpy.isfinite(array).all() for array in arrays.values()):
            raise ReferenceContractError("PySCF returned invalid float64 RHF arrays")
        result["values"] = {
            "nuclear": float(mf.energy_nuc()),
            "electronic": float(mf.energy_elec(dm=density, h1e=h_core, vhf=potential)[0]),
            "total": float(mf.e_tot),
            **{name: array.tolist() for name, array in arrays.items()},
        }
        return result
