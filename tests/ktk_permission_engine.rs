use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn conditional_exile_grants_share_one_subtype_check_across_objects() {
    let p = Player::P0;
    for n in [40, 171] {
        let mut g = scenario(p);
        let pirate = put(&mut g, p.other(), "Siren Stormtamer", Zone::Battlefield);
        for i in 0..n {
            let id = spawn(&mut g, p, Card::GrizzlyBears, Zone::Exile);
            let permission = g
                .grant_exile_play_permission_with_expiry(
                    p,
                    g.object_ref(id),
                    None,
                    ExilePlayExpiry::WhileExiled,
                )
                .unwrap();
            permission.requires_subtype = Some("Pirate");
            if i % 2 == 0 {
                permission.provider_kinds = std::num::NonZeroU16::new(LAND_KIND);
            }
        }
        for enabled in [false, true] {
            if enabled {
                g.change_controller(g.object_ref(pirate), p);
            }
            Game::limit_next_legality_check(20 * g.state.objects.len());
            Game::take_controlled_pirate_count_rows();
            g.check_work(|| {
                ability_evaluation::during_visit(&g, || {
                    for row in &g.state.exile_permissions {
                        assert_eq!(
                            g.exile_permission_guard(row),
                            enabled && row.provider_kinds.is_none()
                        );
                    }
                })
            })
            .expect("a permission list must not scan the battlefield per qualifying row");
            assert!(Game::take_controlled_pirate_count_rows() <= g.state.objects.len());
        }
    }
}
