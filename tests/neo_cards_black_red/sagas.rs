use super::*;

fn has_token(g: &Game, player: Player, subtype: &str) -> usize {
    g.controlled_token_ids(player)
        .filter(|&id| g.has_subtype(id, subtype))
        .count()
}
#[test]
fn chapters_resolve_in_printed_order_and_return_the_new_back_face() {
    let p = Player::P0;
    for (front, back, body) in [
        ("Life of Toshiro Umezawa", "Memory of Toshiro", (2, 3)),
        ("The Long Reach of Night", "Animus of Night's Reach", (0, 4)),
        ("Okiba Reckoner Raid", "Nezumi Road Captain", (2, 2)),
        ("Tribute to Horobi", "Echo of Death's Wail", (3, 3)),
        (
            "Fable of the Mirror-Breaker",
            "Reflection of Kiki-Jiki",
            (2, 2),
        ),
        ("Kumano Faces Kakkazan", "Etching of Kumano", (2, 2)),
        ("The Shattered States Era", "Nameless Conqueror", (3, 3)),
        ("Azusa's Many Journeys", "Likeness of the Seeker", (3, 3)),
    ] {
        let mut g = scenario(p);
        let whole = format!("{front} // {back}");
        let source = put(&mut g, p, &whole, Zone::Hand);
        let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        g.state.objects[enemy as usize].tapped = true;
        let artifact = put(&mut g, p, "Hoard Hauler", Zone::Battlefield);
        let discard = put(&mut g, p.other(), "Mountain", Zone::Hand);
        let own = put(&mut g, p, "Island", Zone::Hand);
        let original = g.object_ref(source);
        cast(&mut g, source, None);
        pair(&mut g);
        for chapter in 1..=2 {
            if chapter == 2 {
                g.precombat_lore_counters();
                g.prepare_triggers();
            }
            assert_eq!(
                g.counter_count(source, CounterKind::Lore),
                chapter,
                "{front}"
            );
            if front == "Life of Toshiro Umezawa" {
                if chapter == 1 {
                    act(&mut g, Action::ChooseMode { mode: 0 });
                    act(
                        &mut g,
                        Action::ChooseTarget {
                            target: Target::Card(enemy),
                        },
                    );
                } else {
                    act(&mut g, Action::ChooseMode { mode: 2 });
                }
            }
            if front == "The Shattered States Era" && chapter == 1 {
                act(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(enemy),
                    },
                );
            }
            if front == "The Long Reach of Night" {
                pair(&mut g);
                if chapter == 1 {
                    act(&mut g, Action::Discard { card: discard });
                } else {
                    if g.legal_actions().contains(&Action::DeclineEffectPayment) {
                        act(&mut g, Action::DeclineEffectPayment);
                    }
                    let object = g.object_ref(enemy);
                    if g.legal_actions().contains(&Action::Sacrifice { object }) {
                        act(&mut g, Action::Sacrifice { object });
                    }
                }
            }
            if front == "Fable of the Mirror-Breaker" && chapter == 2 {
                pair(&mut g);
                act(&mut g, Action::Discard { card: own });
                if g.legal_actions().contains(&Action::DeclineEffectPayment) {
                    act(&mut g, Action::DeclineEffectPayment);
                }
            }
            settle(&mut g);
            match front {
                "Life of Toshiro Umezawa" => {
                    if chapter == 1 {
                        assert_eq!(stats(&g, enemy), (5, 5));
                    } else {
                        assert_eq!(g.state.players[p.index()].life, 22);
                    }
                }
                "The Long Reach of Night" => assert_eq!(
                    g.object_view(if chapter == 1 { discard } else { enemy })
                        .zone,
                    Zone::Graveyard
                ),
                "Okiba Reckoner Raid" => {
                    assert_eq!(g.state.players[p.index()].life, 20 + i128::from(chapter));
                    assert_eq!(
                        g.state.players[p.other().index()].life,
                        20 - i128::from(chapter)
                    );
                }
                "Tribute to Horobi" => {
                    assert_eq!(has_token(&g, p.other(), "Rat"), chapter as usize)
                }
                "Fable of the Mirror-Breaker" => {
                    if chapter == 1 {
                        assert_eq!(has_token(&g, p, "Goblin"), 1);
                    } else {
                        assert_eq!(g.object_view(own).zone, Zone::Graveyard);
                        assert_eq!(g.hand_count(p), 1);
                    }
                }
                "Kumano Faces Kakkazan" => {
                    assert_eq!(g.state.players[p.other().index()].life, 19);
                    if chapter == 2 {
                        let creature = put(&mut g, p, "Bear Cub", Zone::Hand);
                        cast(&mut g, creature, None);
                        settle(&mut g);
                        assert_eq!(g.counter_count(creature, CounterKind::PlusOne), 1);
                    }
                }
                "The Shattered States Era" => {
                    assert_eq!(g.object_view(enemy).controller, p);
                    assert!(!g.object_view(enemy).tapped);
                    assert!(g.keywords(enemy).contains(Keywords::HASTE));
                    assert_eq!(stats(&g, enemy), (if chapter == 1 { 3 } else { 4 }, 3));
                }
                _ => {
                    if chapter == 1 {
                        assert_eq!(g.state.players[p.index()].extra_land_plays_remaining, 1);
                    } else {
                        assert_eq!(g.state.players[p.index()].life, 23);
                    }
                }
            }
        }
        g.precombat_lore_counters();
        g.prepare_triggers();
        settle(&mut g);
        assert!(g.on_battlefield(source), "{back}");
        assert_ne!(original, g.object_ref(source));
        assert_eq!(g.object_view(source).name(), back);
        assert_eq!(stats(&g, source), body, "{back}");
        if back == "Nezumi Road Captain" {
            assert!(g.keywords(artifact).contains(Keywords::MENACE));
        }
        if back == "Echo of Death's Wail" {
            assert_eq!(has_token(&g, p, "Rat"), 2);
            assert_eq!(has_token(&g, p.other(), "Rat"), 0);
        }
        if back == "Nameless Conqueror" {
            assert!(
                g.keywords(source)
                    .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
            );
        }
    }
}
