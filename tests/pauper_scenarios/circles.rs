use crate::support::*;
use rustmage_core::engine::*;
const P: Player = Player::P0;

use super::keywords::{pass_pair, pay_activation};
use crate::flows::apply_raw_and_index;
const Q: Player = Player::P1;

fn hit(g: &mut Game, source: CardId, p: Player, colors: u8) {
    let mut event = DamageEvent {
        target: Target::Player(p),
        source: g.damage_source(source),
        combat: false,
        preventable: true,
        amount: 2,
    };
    event.source.facts.colors = colors;
    g.apply_damage_batch(&[event]);
    g.advance_replacements(true);
}

#[test]
fn colored_prevention_is_chosen_on_resolution_and_rechecked_at_damage() {
    for (name, src, mask) in [
        ("Circle of Protection: White", "Elite Vanguard", 1),
        ("Circle of Protection: Blue", "Air Elemental", 2),
        ("Circle of Protection: Black", "Sengir Vampire", 4),
        ("Circle of Protection: Red", "Hill Giant", 8),
        ("Circle of Protection: Green", "Grizzly Bears", 16),
        ("Rune of Protection: White", "Elite Vanguard", 1),
        ("Rune of Protection: Blue", "Air Elemental", 2),
        ("Rune of Protection: Black", "Sengir Vampire", 4),
        ("Rune of Protection: Red", "Hill Giant", 8),
        ("Rune of Protection: Green", "Grizzly Bears", 16),
    ] {
        let rune = name.starts_with("Rune");
        if rune {
            let mut g = scenario(P);
            let c = put(&mut g, P, name, Zone::Hand);
            pay_activation(&mut g, c, 1, [0, 0, 0, 0, 0, 2], None);
            settle(&mut g);
            assert_eq!(g.object_view(c).zone, Zone::Graveyard);
            assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        }
        let mut g = scenario(P);
        let shield = put(&mut g, P, name, Zone::Battlefield);
        let other = put(&mut g, Q, "Bone Saw", Zone::Battlefield);
        pay_activation(
            &mut g,
            shield,
            0,
            if rune {
                [1, 0, 0, 0, 0, 0]
            } else {
                [0, 0, 0, 0, 0, 1]
            },
            None,
        );
        let mut empty = g.clone();
        if mask != 1 {
            settle(&mut empty);
            assert!(
                empty
                    .observe(P)
                    .chosen_source_shields
                    .is_none_or(|rows| rows.is_empty())
            );
        }
        let dealer = put(&mut g, Q, src, Zone::Battlefield);
        pass_pair(&mut g);
        let view = g.observe(P).damage_source_choice.unwrap();
        assert!(view.candidates.contains(&g.object_ref(dealer)));
        assert_eq!(view.candidates.contains(&g.object_ref(shield)), mask == 1);
        let source = g.object_ref(other);
        reject(&mut g, Action::ChooseDamageSource { source });
        let source = g.object_ref(dealer);
        apply_raw_and_index(&mut g, Action::ChooseDamageSource { source });
        settle(&mut g);
        g.move_object(shield, Zone::Graveyard);
        hit(&mut g, dealer, Q, mask);
        hit(&mut g, dealer, P, 0);
        hit(&mut g, dealer, P, mask);
        assert_eq!(
            (g.state.players[0].life, g.state.players[1].life),
            (18, 18),
            "{name}"
        );
        hit(&mut g, dealer, P, mask);
        assert_eq!(g.state.players[0].life, 16);
    }
}

#[test]
fn pay_life_to_prevent_one_hit_from_the_chosen_spell() {
    let mut g = scenario(Q);
    let spell = put(&mut g, Q, "Shock", Zone::Hand);
    let aura = put(&mut g, P, "Righteous Aura", Zone::Battlefield);
    cast(&mut g, spell, Some(Target::Player(P)));
    act(&mut g, Action::Pass);
    pay_activation(&mut g, aura, 0, [1, 0, 0, 0, 0, 0], None);
    assert_eq!(g.state.players[0].life, 18);
    pass_pair(&mut g);
    let source = g.object_ref(spell);
    apply_raw_and_index(&mut g, Action::ChooseDamageSource { source });
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 18);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}
