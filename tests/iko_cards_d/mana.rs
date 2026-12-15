use super::*;

#[test]
fn crystals_and_triomes_produce_exactly_the_three_matching_colors() {
    for (clan, colors) in [
        ("Indatha", [0, 2, 4]),
        ("Ketria", [1, 3, 4]),
        ("Raugrin", [0, 1, 3]),
        ("Savai", [0, 2, 3]),
        ("Zagoth", [1, 2, 4]),
    ] {
        let mut g = scenario(P);
        let rock = put(&mut g, P, &format!("{clan} Crystal"), Zone::Hand);
        g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
        cast(&mut g, rock, None);
        settle(&mut g);
        assert!(!g.object_view(rock).tapped);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        iko_mana::assert_colors(&mut g, rock, &colors);

        let mut g = scenario(P);
        let land = put(&mut g, P, &format!("{clan} Triome"), Zone::Hand);
        act(&mut g, Action::PlayLand { card: land });
        let view = g.object_view(land);
        assert!(view.tapped);
        for (index, name) in ["Plains", "Island", "Swamp", "Mountain", "Forest"]
            .iter()
            .enumerate()
        {
            assert_eq!(
                view.has_subtype(name),
                colors.contains(&index),
                "{clan} {name}"
            );
        }
        iko_mana::assert_colors(&mut g, land, &colors);
    }
}

#[test]
fn crystals_cycle_for_two_and_triomes_for_three_including_during_an_opponents_turn() {
    for clan in ["Indatha", "Ketria", "Raugrin", "Savai", "Zagoth"] {
        for (suffix, fee, ability) in [("Crystal", 2, 1), ("Triome", 3, 0)] {
            let mut g = scenario(Q);
            let id = put(&mut g, P, &format!("{clan} {suffix}"), Zone::Hand);
            let next = put(&mut g, P, "Bear Cub", Zone::Library);
            act(&mut g, Action::Pass);
            g.state.players[0].mana = [0, 0, 0, 0, 0, fee - 1];
            reject(&mut g, activate(id, ability));
            g.state.players[0].mana[5] = fee;
            branch(&mut g, activate(id, ability));
            pay(&mut g);
            assert_eq!(g.state.players[0].mana, [0; 6]);
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            assert_eq!(g.object_view(next).zone, Zone::Library);
            settle(&mut g);
            assert_eq!(g.object_view(next).zone, Zone::Hand);
            assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        }
    }
}
