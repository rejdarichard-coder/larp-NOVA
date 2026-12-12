use larp_formats::texture::{Desc, Dimension, Layout, Swizzle};

#[test]
fn nova_texture_matches_individual_addresses() {
    for mode in [0, 1, 2, 5, 6, 9, 10] {
        for element_bytes in [1, 2, 4, 8, 16] {
            for width in [256, 519] {
                let layout = Layout::new(&Desc {
                    dimension: Dimension::Tex2d,
                    width,
                    height: 19,
                    depth: 2,
                    mips: 6,
                    element_bytes,
                    block: 1,
                    samples: 1,
                    swizzle: Swizzle(mode),
                })
                .unwrap();
                let n = element_bytes as usize;
                for (level, m) in layout.mips.iter().enumerate() {
                    let mip = level as u32;
                    let pitch = m.width as usize * n + if width == 256 { 0 } else { 13 };
                    let input: Vec<_> = (0..pitch * m.height as usize)
                        .map(|i| (i % 251) as u8)
                        .collect();
                    let mut expected = vec![0xcd; layout.size as usize];
                    let mut output = vec![0xcd; input.len()];
                    for y in 0..m.height {
                        for x in 0..m.width {
                            let to = layout.offset(mip, x, y, 1).unwrap() as usize;
                            let from = y as usize * pitch + x as usize * n;
                            expected[to..to + n].copy_from_slice(&input[from..from + n]);
                        }
                    }
                    let mut tiled = vec![0xcd; expected.len()];
                    layout.tile(&mut tiled, mip, 1, &input, pitch, 0).unwrap();
                    assert!(tiled == expected, "{mode} {element_bytes} {width} {mip}");
                    layout
                        .detile(&expected, mip, 1, &mut output, pitch, 0)
                        .unwrap();
                    for (a, b) in output.chunks(pitch).zip(input.chunks(pitch)) {
                        let len = m.width as usize * n;
                        assert_eq!(&a[..len], &b[..len]);
                        assert!(a[len..].iter().all(|&v| v == 0xcd));
                    }
                }
            }
        }
    }
}

#[test]
fn nova_volume_rows_preserve_depth_gaps() {
    for mode in [0, 5, 9, 17] {
        for block in [1, 4] {
            let layout = Layout::new(&Desc {
                dimension: Dimension::Tex3d,
                width: 1024,
                height: 17,
                depth: 5,
                mips: 4,
                element_bytes: 8,
                block,
                samples: 1,
                swizzle: Swizzle(mode),
            })
            .unwrap();
            if !layout.addressable() {
                continue;
            }
            let m = &layout.mips[0];
            let pitch = m.width as usize * 8;
            let depth_pitch = pitch * m.height as usize + 63;
            let mut linear = vec![0xcc; depth_pitch * 5];
            let mut tiled = vec![0xaa; layout.size as usize];
            for z in 0..5 {
                for y in 0..m.height {
                    for x in 0..m.width {
                        let pos = layout.offset(0, x, y, z).unwrap() as usize;
                        let at = z as usize * depth_pitch + y as usize * pitch + x as usize * 8;
                        let word = (at as u64).to_le_bytes();
                        tiled[pos..pos + 8].copy_from_slice(&word);
                        linear[at..at + 8].copy_from_slice(&word);
                    }
                }
            }
            let mut back = vec![0xcc; linear.len()];
            layout
                .detile(&tiled, 0, 0, &mut back, pitch, depth_pitch)
                .unwrap();
            assert!(linear == back);
            let mut copied = vec![0xaa; tiled.len()];
            layout
                .tile(&mut copied, 0, 0, &linear, pitch, depth_pitch)
                .unwrap();
            assert!(tiled == copied);
        }
    }
}
