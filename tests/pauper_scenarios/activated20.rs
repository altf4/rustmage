//! Colors a land could produce are distinct from the types of mana it could produce.
use crate::flows::apply_raw_and_index;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn reflect_only_colors_of_lands_controlled_by_the_specified_player() {
    let p = Player::P0;
    for (name, who) in [
        ("Harvester Druid", p),
        ("Quirion Explorer", p.other()),
        ("Sylvok Explorer", p.other()),
    ] {
        let mut g = scenario(p);
        let card = put(&mut g, p, name, Zone::Battlefield);
        let produce = |production| Action::ActivateMana {
            card,
            ability: 0,
            production,
            payment: [0; 6],
            counter_payment: Counters::default(),
        };
        g.state.players[0].mana = [0; 6];
        put(&mut g, who, "Wastes", Zone::Battlefield);
        put(&mut g, who.other(), "Swamp", Zone::Battlefield);
        let mut empty = g.clone();
        apply_raw_and_index(&mut empty, produce([0; 6]));
        assert!(empty.object_view(card).tapped);
        assert_eq!(empty.state.players[0].mana, [0; 6]);
        let blue = put(&mut g, who, "Island", Zone::Battlefield);
        let red = put(&mut g, who, "Mountain", Zone::Battlefield);
        g.state.objects[blue as usize].tapped = true;
        g.state.objects[red as usize].tapped = true;
        for wrong in [[0, 0, 1, 0, 0, 0], [0, 0, 0, 0, 0, 1]] {
            reject(&mut g, produce(wrong));
        }
        for output in [[0, 1, 0, 0, 0, 0], [0, 0, 0, 1, 0, 0]] {
            let mut paid = g.clone();
            apply_raw_and_index(&mut paid, produce(output));
            assert!(paid.object_view(card).tapped);
            assert_eq!(paid.state.players[0].mana, output);
            assert!(paid.state.stack.is_empty());
        }
        g.move_object(red, Zone::Graveyard);
        reject(&mut g, produce([0, 0, 0, 1, 0, 0]));
        apply_raw_and_index(&mut g, produce([0, 1, 0, 0, 0, 0]));
        assert_eq!(g.state.players[0].mana, [0, 1, 0, 0, 0, 0]);
    }
}
