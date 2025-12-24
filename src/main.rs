use teleia::*;

mod palette;

struct Bits {
    bytes: Vec<u8>,
    idx: usize,
    bidx: usize,
}
impl Bits {
    pub fn new(bytes: Vec<u8>) -> Self { Self { bytes, idx: 0, bidx: 0 } }
    fn pop_bit(&mut self) -> Option<bool> {
        let w = self.bytes.get(self.idx)?;
        let ret = (w >> self.bidx) & 0b1;
        self.bidx += 1;
        if self.bidx > 7 { self.bidx = 0; self.idx += 1; }
        Some(ret == 1)
    }
    fn pop_bits(&mut self, count: usize) -> Option<u32> {
        let mut ret = 0;
        for shift in 0..count {
            ret |= (self.pop_bit()? as u32) << shift;
        }
        Some(ret)
    }
    fn pop_byte(&mut self) -> Option<u8> { Some(self.pop_bits(8)? as u8) }
}

fn decompress(bytes: Vec<u8>) -> Option<Vec<u8>> {
    let mut ret = Vec::new();
    let mut bits = Bits::new(bytes);
    if bits.pop_byte()? != 0 {
        panic!("no leading 0 byte");
    }
    while let Some(bty) = bits.pop_bit() { println!("off: {}", bits.idx); match bty {
        false => {
            let b = bits.pop_byte()?;
            println!("constant byte {}", b);
            ret.push(b);
        },
        true => {
            let mut bytes_to_read = 2;
            let mut off_sequential_ones = 0;
            for _ in 0..3 {
                if bits.pop_bit()? { off_sequential_ones += 1; }
                else { break; }
            }
            let (bitcount, addend) = match off_sequential_ones {
                0 => (6, 1),
                1 => (9, 65),
                2 => (12, 577),
                3 => (20, 4673),
                _ => unreachable!("bad sequential bits"),
            };
            let mut num = bits.pop_bits(bitcount)?;
            if bitcount == 20 {
                if num == 0x000FFFFF { break; }
                else { bytes_to_read += 1; }
            }
            num += addend;
            let idx = ret.len() - num as usize;
            let mut sequential_ones = 0;
            for i in 0..12 {
                if i == 11 {
                    if bits.pop_bit()? { panic!("malformed data! expected 0-bit terminator!"); }
                    break;
                } else {
                    if bits.pop_bit()? { sequential_ones += 1; } else { break; }
                }
            }
            bytes_to_read += (1 << sequential_ones) - 1;
            bytes_to_read += bits.pop_bits(sequential_ones)? as usize;
            println!("reading {} bytes from {}", bytes_to_read, idx);
            for i in 0..bytes_to_read {
                ret.push(ret[idx + i]);
            }
        },
    }}
    Some(ret)
}

struct Game {
    tex: texture::Texture,
    shader_flat: shader::Shader,
}
impl Game {
    fn new(ctx: &context::Context) -> Self {
        // let tex = texture::Texture::new(ctx, include_bytes!("assets/textures/mrgreen.png"));
        let tex = texture::Texture::new_empty(ctx);
        let off = 0x1159e; let len = 5000;
        let bytes = std::fs::read("Bonzi.acs").unwrap()[off..off+len].to_vec();
        let res = decompress(bytes).unwrap();
        let colors: Vec<u8> = res.into_iter().flat_map(|idx| {
            if idx == 254 {
                [0, 0, 0, 0]
            } else {
                let c = palette::PALETTE[idx as usize];
                [c.2, c.1, c.0, 255]
            }
        }).collect();
        tex.upload_rgba8(ctx, 200, 160, &colors);
        let shader_flat = shader::Shader::new(
            ctx,
            include_str!("assets/shaders/flat/vert.glsl"),
            include_str!("assets/shaders/flat/frag.glsl"),
        );
        Self {
            tex,
            shader_flat,
        }
    }
}
impl state::Game for Game {
    fn render(&mut self, ctx: &context::Context, st: &mut state::State) -> Erm<()> {
        ctx.clear();
        st.bind_2d(ctx, &self.shader_flat);
        self.shader_flat.set_position_2d_helper(ctx, st,
            &glam::Vec2::new(0.0, 0.0), &glam::Vec2::new(200.0, 160.0),
            &glam::Quat::from_rotation_z(st.tick as f32 / 100.0),
        );
        self.tex.bind(ctx);
        st.mesh_square.render(ctx);
        Ok(())
    }
}

pub fn main() {
    teleia::run("ACS test", 240, 160, teleia::Options::empty(), Game::new).unwrap();
}
