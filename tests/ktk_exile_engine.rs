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

#[test]
fn permission_ranges_keep_overlapping_grants_and_refresh_after_departure() {
    let mut game = scenario(P);
    let first = spawn(&mut game, P, Card::GrizzlyBears, Zone::Exile);
    let last = spawn(&mut game, P, Card::HillGiant, Zone::Exile);
    let object = game.object_ref(first);
    game.grant_exile_free_permission(Q, game.object_ref(last));
    game.grant_exile_free_permission(P, object);
    game.grant_exile_free_permission(Q, object);
    game.grant_exile_play_permission_with_expiry(P, object, None, ExilePlayExpiry::WhileExiled);
    ability_evaluation::during_visit(&game, || {
        assert!(game.has_exile_free_permission(P, first));
        assert!(game.has_exile_free_permission(Q, first));
        assert!(game.has_printed_cost_exile_permission(P, first));
        assert!(!game.has_printed_cost_exile_permission(Q, first));
        assert!(!game.has_exile_free_permission(P, last));
        assert!(game.has_exile_free_permission(Q, last));
    });
    game.move_object(first, Zone::Hand);
    game.move_object(first, Zone::Exile);
    assert_ne!(object, game.object_ref(first));
    ability_evaluation::during_visit(&game, || {
        assert!(!game.has_exile_free_permission(P, first));
        assert!(!game.has_printed_cost_exile_permission(P, first));
        assert!(game.has_exile_free_permission(Q, last));
    });
}
