use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use rxing::common::BitMatrix;
use rxing::common::reedsolomon::{
    GenericGFRef, PredefinedGenericGF, ReedSolomonDecoder, ReedSolomonEncoder,
};

#[cfg(feature = "decoders")]
use rxing::common::{DefaultGridSampler, GridSampler, Quadrilateral};
#[cfg(feature = "decoders")]
use rxing::point;

fn reed_solomon(c: &mut Criterion) {
    let mut group = c.benchmark_group("core_reed_solomon");

    let qr_field: GenericGFRef = PredefinedGenericGF::QrCodeField256.into();
    let dm_field: GenericGFRef = PredefinedGenericGF::DataMatrixField256.into();
    let aztec12_field: GenericGFRef = PredefinedGenericGF::AztecData12.into();

    // --- Encoding ---
    {
        let mut qr_enc = ReedSolomonEncoder::new(qr_field).expect("qr rs encoder");
        let base_qr: Vec<i32> = (0..223)
            .map(|i| (i * 37 + 11) % 256)
            .chain(std::iter::repeat_n(0, 32))
            .collect();
        group.bench_function(BenchmarkId::new("encode", "qr_gf256_223_32"), |b| {
            let mut buf = vec![0i32; 255];
            b.iter(|| {
                buf.copy_from_slice(&base_qr);
                qr_enc.encode(black_box(&mut buf), 32).expect("rs encode");
                buf[254]
            });
        });

        let mut dm_enc = ReedSolomonEncoder::new(dm_field).expect("dm rs encoder");
        let base_dm: Vec<i32> = (0..62)
            .map(|i| (i * 53 + 7) % 256)
            .chain(std::iter::repeat_n(0, 36))
            .collect();
        group.bench_function(BenchmarkId::new("encode", "datamatrix_gf256_62_36"), |b| {
            let mut buf = vec![0i32; 98];
            b.iter(|| {
                buf.copy_from_slice(&base_dm);
                dm_enc.encode(black_box(&mut buf), 36).expect("rs encode");
                buf[97]
            });
        });

        let mut az_enc = ReedSolomonEncoder::new(aztec12_field).expect("aztec12 rs encoder");
        let base_az: Vec<i32> = (0..200)
            .map(|i| (i * 197 + 23) % 4096)
            .chain(std::iter::repeat_n(0, 50))
            .collect();
        group.bench_function(BenchmarkId::new("encode", "aztec_gf4096_200_50"), |b| {
            let mut buf = vec![0i32; 250];
            b.iter(|| {
                buf.copy_from_slice(&base_az);
                az_enc.encode(black_box(&mut buf), 50).expect("rs encode");
                buf[249]
            });
        });
    }

    // --- Decoding (0 errors, 4 errors, max 16 errors) ---
    {
        let mut qr_enc = ReedSolomonEncoder::new(qr_field).expect("qr rs encoder");
        let mut valid_qr: Vec<i32> = (0..223)
            .map(|i| (i * 37 + 11) % 256)
            .chain(std::iter::repeat_n(0, 32))
            .collect();
        qr_enc.encode(&mut valid_qr, 32).expect("rs encode");
        let qr_dec = ReedSolomonDecoder::new(qr_field);

        for error_count in [0usize, 4, 16] {
            let mut corrupted = valid_qr.clone();
            for e in 0..error_count {
                let pos = (e * 15 + 3) % corrupted.len();
                corrupted[pos] ^= 0x5A ^ (e as i32 + 1);
            }

            // Validate once before timing.
            {
                let mut check = corrupted.clone();
                let fixed = qr_dec.decode(&mut check, 32).expect("rs decode");
                assert_eq!(fixed, error_count);
                assert_eq!(check, valid_qr);
            }

            group.bench_function(
                BenchmarkId::new("decode_qr_gf256_255_32ec", format!("{error_count}_errors")),
                |b| {
                    let mut buf = vec![0i32; corrupted.len()];
                    b.iter(|| {
                        buf.copy_from_slice(&corrupted);
                        qr_dec.decode(black_box(&mut buf), 32).expect("rs decode")
                    });
                },
            );
        }
    }

    // --- Refusing blocks of misread words, what a misread symbol hands the decoder ---
    {
        let qr_dec = ReedSolomonDecoder::new(qr_field);
        // QR blocks of version 1-M and of version 40-L, 64 blocks of each.
        for (label, len, ec) in [("26_10ec", 26usize, 10i32), ("148_30ec", 148, 30)] {
            let mut state = 0x9E37_79B9u32;
            let misread: Vec<Vec<i32>> = (0..64)
                .map(|_| {
                    (0..len)
                        .map(|_| {
                            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                            (state >> 24) as i32
                        })
                        .collect()
                })
                .collect();
            // Validate once before timing.
            for block in &misread {
                assert!(qr_dec.decode(&mut block.clone(), ec).is_err());
            }
            group.bench_function(
                BenchmarkId::new("decode_refused_qr_gf256_x64", label),
                |b| {
                    let mut buf = vec![0i32; len];
                    b.iter(|| {
                        let mut refused = 0;
                        for block in &misread {
                            buf.copy_from_slice(block);
                            refused += usize::from(qr_dec.decode(black_box(&mut buf), ec).is_err());
                        }
                        refused
                    });
                },
            );
        }
    }

    group.finish();
}

fn bit_matrix_ops(c: &mut Criterion) {
    let mut group = c.benchmark_group("core_bit_matrix");

    let mut base_512 = BitMatrix::new(512, 512).expect("512x512 matrix");
    for y in 16..496 {
        for x in 16..496 {
            if ((x ^ y) & 3) == 0 {
                base_512.set(x, y);
            }
        }
    }

    group.bench_function("flip_self_512x512", |b| {
        let mut m = base_512.clone();
        b.iter(|| {
            black_box(&mut m).flip_self();
        });
    });

    group.bench_function("get_all_rows_512x512", |b| {
        b.iter(|| {
            let mut acc = 0usize;
            for y in 0..512 {
                acc += black_box(&base_512).getRow(y).get_size();
            }
            acc
        });
    });

    group.bench_function("get_enclosing_rectangle_512x512", |b| {
        b.iter(|| black_box(&base_512).getEnclosingRectangle());
    });

    let base_256 = BitMatrix::new(256, 256).expect("256x256 matrix");
    group.bench_function("rotate90_256x256", |b| {
        let mut m = base_256.clone();
        b.iter(|| {
            black_box(&mut m).rotate90();
        });
    });
    group.bench_function("rotate180_256x256", |b| {
        let mut m = base_256.clone();
        b.iter(|| {
            black_box(&mut m).rotate180();
        });
    });

    group.finish();
}

#[cfg(feature = "decoders")]
fn grid_sampler(c: &mut Criterion) {
    let mut group = c.benchmark_group("core_grid_sampler");
    let sampler = DefaultGridSampler;

    let mut image = BitMatrix::new(1000, 1000).expect("1000x1000 matrix");
    for y in 0..1000 {
        for x in 0..1000 {
            if ((x / 5) + (y / 5)) % 2 == 0 {
                image.set(x, y);
            }
        }
    }

    for (label, dim) in [("qr_v3_29x29", 29u32), ("qr_v40_177x177", 177u32)] {
        let d = dim as f32;
        let dst = Quadrilateral::new(point(0.0, 0.0), point(d, 0.0), point(d, d), point(0.0, d));
        // Slightly perspective-warped quad inside the 1000x1000 image.
        let src = Quadrilateral::new(
            point(120.0, 110.0),
            point(880.0, 140.0),
            point(850.0, 890.0),
            point(95.0, 860.0),
        );

        let (sampled, _) = sampler
            .sample_grid_detailed(&image, dim, dim, dst, src)
            .expect("grid sample");
        assert_eq!(sampled.width(), dim);

        group.bench_function(BenchmarkId::new("sample_grid_detailed", label), |b| {
            b.iter(|| {
                sampler
                    .sample_grid_detailed(black_box(&image), dim, dim, dst, src)
                    .expect("grid sample")
            });
        });
    }

    group.finish();
}

fn all_core_benches(c: &mut Criterion) {
    reed_solomon(c);
    bit_matrix_ops(c);
    #[cfg(feature = "decoders")]
    grid_sampler(c);
}

criterion_group!(benches, all_core_benches);
criterion_main!(benches);
