//! Disc flip calculation for move execution.

use crate::bitboard::Bitboard;
use crate::square::Square;

#[allow(dead_code)]
mod flip_scalar;
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod flip_wasm_simd;
mod lrmask;

/// Calculates which opponent discs would be flipped by placing a disc at `sq`.
///
/// Dispatches to WebAssembly SIMD when enabled, otherwise the scalar fallback.
#[inline(always)]
pub fn flip(sq: Square, player: Bitboard, opponent: Bitboard) -> Bitboard {
    cfg_select! {
        all(target_arch = "wasm32", target_feature = "simd128") => {
            Bitboard::new(flip_wasm_simd::flip(sq, player.bits(), opponent.bits()))
        }
        _ => Bitboard::new(flip_scalar::flip(sq, player.bits(), opponent.bits())),
    }
}

/// Computes flips for two squares sharing the same `(player, opponent)` board.
#[cfg(test)]
#[inline(always)]
pub fn flip2(
    sq1: Square,
    sq2: Square,
    player: Bitboard,
    opponent: Bitboard,
) -> (Bitboard, Bitboard) {
    cfg_select! {
        all(target_arch = "wasm32", target_feature = "simd128") => {
            let ctx = flip_wasm_simd::BoardCtx::new(player.bits(), opponent.bits());
            let (f0, f1) = ctx.flip2(sq1.index(), sq2.index());
            (Bitboard::new(f0), Bitboard::new(f1))
        }
        _ => (flip(sq1, player, opponent), flip(sq2, player, opponent)),
    }
}

/// Computes flips for three squares sharing the same `(player, opponent)` board.
#[cfg(test)]
#[inline(always)]
pub fn flip3(
    sq1: Square,
    sq2: Square,
    sq3: Square,
    player: Bitboard,
    opponent: Bitboard,
) -> (Bitboard, Bitboard, Bitboard) {
    cfg_select! {
        all(target_arch = "wasm32", target_feature = "simd128") => {
            let ctx = flip_wasm_simd::BoardCtx::new(player.bits(), opponent.bits());
            let (f0, f1, f2) = ctx.flip3(sq1.index(), sq2.index(), sq3.index());
            (Bitboard::new(f0), Bitboard::new(f1), Bitboard::new(f2))
        }
        _ => (
            flip(sq1, player, opponent),
            flip(sq2, player, opponent),
            flip(sq3, player, opponent),
        ),
    }
}

/// Computes flips for four squares sharing the same `(player, opponent)` board.
#[cfg(test)]
#[inline(always)]
pub fn flip4(
    sq1: Square,
    sq2: Square,
    sq3: Square,
    sq4: Square,
    player: Bitboard,
    opponent: Bitboard,
) -> (Bitboard, Bitboard, Bitboard, Bitboard) {
    cfg_select! {
        all(target_arch = "wasm32", target_feature = "simd128") => {
            let ctx = flip_wasm_simd::BoardCtx::new(player.bits(), opponent.bits());
            let (f0, f1, f2, f3) = ctx.flip4(sq1.index(), sq2.index(), sq3.index(), sq4.index());
            (
                Bitboard::new(f0),
                Bitboard::new(f1),
                Bitboard::new(f2),
                Bitboard::new(f3),
            )
        }
        _ => (
            flip(sq1, player, opponent),
            flip(sq2, player, opponent),
            flip(sq3, player, opponent),
            flip(sq4, player, opponent),
        ),
    }
}

#[cfg(test)]
mod tests {
    use crate::board::Board;
    use rand::{RngExt, SeedableRng, rngs::StdRng};

    use super::*;

    #[test]
    fn test_flip() {
        let p = Bitboard::from_square(Square::D5) | Bitboard::from_square(Square::E4);
        let o = Bitboard::from_square(Square::D4) | Bitboard::from_square(Square::E5);
        assert_eq!(flip(Square::C4, p, o), Bitboard::from_square(Square::D4));
        assert_eq!(flip(Square::D3, p, o), Bitboard::from_square(Square::D4));
        assert_eq!(flip(Square::E6, p, o), Bitboard::from_square(Square::E5));
        assert_eq!(flip(Square::F5, p, o), Bitboard::from_square(Square::E5));
    }

    #[test]
    fn test_flip_2() {
        let board = Board::from_string(
            "XXXXXXXOXOOXXXXOXOXXXOXOXOOXOXXOXOXOOOXOXOOOOOXOXOOOXXXO-X-OXOOO",
            crate::player_color::PlayerColor::Black,
        )
        .unwrap();
        let flipped = flip(Square::A8, board.player(), board.opponent());
        let expected = Bitboard::from_square(Square::B7)
            | Bitboard::from_square(Square::C6)
            | Bitboard::from_square(Square::D5)
            | Bitboard::from_square(Square::E4)
            | Bitboard::from_square(Square::F3);
        assert_eq!(flipped, expected);
    }

    #[test]
    fn flip_batches_match_scalar() {
        let mut rng = StdRng::seed_from_u64(0xc0ff_ee15_d15e_a5ed);
        for _ in 0..1024 {
            let p: u64 = rng.random();
            let o = rng.random::<u64>() & !p;
            let sq1 = Square::from_u8(rng.random::<u8>() % 64).unwrap();
            let sq2 = Square::from_u8(rng.random::<u8>() % 64).unwrap();
            let sq3 = Square::from_u8(rng.random::<u8>() % 64).unwrap();
            let sq4 = Square::from_u8(rng.random::<u8>() % 64).unwrap();
            let pb = Bitboard::new(p);
            let ob = Bitboard::new(o);

            let (a2, b2) = flip2(sq1, sq2, pb, ob);
            assert_eq!(a2.bits(), flip_scalar::flip(sq1, p, o));
            assert_eq!(b2.bits(), flip_scalar::flip(sq2, p, o));

            let (a3, b3, c3) = flip3(sq1, sq2, sq3, pb, ob);
            assert_eq!(a3.bits(), flip_scalar::flip(sq1, p, o));
            assert_eq!(b3.bits(), flip_scalar::flip(sq2, p, o));
            assert_eq!(c3.bits(), flip_scalar::flip(sq3, p, o));

            let (a4, b4, c4, d4) = flip4(sq1, sq2, sq3, sq4, pb, ob);
            assert_eq!(a4.bits(), flip_scalar::flip(sq1, p, o));
            assert_eq!(b4.bits(), flip_scalar::flip(sq2, p, o));
            assert_eq!(c4.bits(), flip_scalar::flip(sq3, p, o));
            assert_eq!(d4.bits(), flip_scalar::flip(sq4, p, o));
        }
    }
}
