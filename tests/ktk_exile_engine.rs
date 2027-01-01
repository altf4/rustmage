//! Countered spells, face-filtered exile permissions and immediate cast offers.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn exile_permission_lookups_share_one_visit_for_unrelated_cards() {
    for n in [40, 171] {
        let mut game = scenario(P);
        let mut unrelated = Vec::new();
        for _ in 0..n {
            let granted = spawn(&mut game, Q, Card::GrizzlyBears, Zone::Exile);
            game.grant_exile_free_permission(P, game.object_ref(granted));
            unrelated.push(spawn(&mut game, Q, Card::HillGiant, Zone::Exile));
        }
        Game::limit_next_legality_check(40 * game.state.objects.len());
        game.check_work(|| {
            ability_evaluation::during_visit(&game, || {
                for &id in &unrelated {
                    assert!(!game.has_exile_free_permission(P, id));
                }
            })
        })
        .expect("negative lookups must not scan every permission for each card");
    }
}
