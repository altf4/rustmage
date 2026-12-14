use super::*;

#[test]
fn sacrificing_the_borrowed_recipient_of_gifts_draws_two_and_returns_it_to_its_owner_untapped() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let old = g.object_ref(bear);
    g.change_controller(old, p);
    let gifts = put(&mut g, p, "Demonic Gifts", Zone::Hand);
    cast(&mut g, gifts, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (4, 2));
    let rites = put(&mut g, p, "Village Rites", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: rites });
    additional(&mut g, bear);
    pay_if_offered(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    settle_choices(&mut g);
    assert_eq!(g.hand_count(p), 2);
    let returned = g.object_view(bear);
    assert_eq!(
        (returned.zone, returned.controller, returned.tapped),
        (Zone::Battlefield, p.other(), false)
    );
    assert_ne!(old, g.object_ref(bear));
    assert_eq!(stats(&g, bear), (2, 2));
}

#[test]
fn exiling_a_creature_card_funds_only_the_chosen_rider_or_robber_and_taps_it() {
    let p = Player::P1;
    for (name, colored) in [("Dread Rider", 1), ("Vault Robber", 0)] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Battlefield);
        let unsuitable = put(&mut g, p, "Forest", Zone::Graveyard);
        put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
        g.state.players[p.index()].mana = [0, 0, colored, 0, 0, 1];
        reject(&mut g, activation(source, 0));
        let material = put(&mut g, p, "Hill Giant", Zone::Graveyard);
        act(&mut g, activation(source, 0));
        if colored == 1 {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(p.other()),
                },
            );
            finish_targets(&mut g);
        }
        let bad = g.object_ref(unsuitable);
        reject(&mut g, Action::ChooseAdditionalCost { object: bad });
        additional(&mut g, material);
        pay_if_offered(&mut g);
        assert_eq!(g.object_view(material).zone, Zone::Exile);
        assert!(g.object_view(source).tapped);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        settle(&mut g);
        assert_eq!(
            g.state.players[p.other().index()].life,
            if colored == 1 { 17 } else { 20 }
        );
        assert_eq!(factory_tokens(&g, p, 5302).len(), usize::from(colored == 0));
    }
}

#[test]
fn egon_requires_two_exiles_and_its_other_face_mills_and_can_spend_the_milled_creature() {
    let p = Player::P1;
    for enough in [false, true] {
        let mut g = scenario(p.other());
        let god = put(&mut g, p, "Egon, God of Death", Zone::Battlefield);
        let first = put(&mut g, p, "Hill Giant", Zone::Graveyard);
        let second = put(
            &mut g,
            p,
            "Forest",
            if enough { Zone::Graveyard } else { Zone::Hand },
        );
        g.begin_step(Step::End);
        pass_pair(&mut g);
        pass_pair(&mut g);
        if enough {
            for id in [first, second] {
                resolution_object(&mut g, id);
            }
            assert_eq!(g.object_view(god).zone, Zone::Battlefield);
            assert_eq!(g.object_view(first).zone, Zone::Exile);
            assert_eq!(g.object_view(second).zone, Zone::Exile);
        } else {
            assert_eq!(g.object_view(god).zone, Zone::Graveyard);
            assert_eq!(g.object_view(first).zone, Zone::Graveyard);
            assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
        }
    }
    let mut g = scenario(p);
    let god = put(&mut g, p, "Egon, God of Death", Zone::Hand);
    act(&mut g, Action::AnnounceBack { card: god });
    pay(&mut g);
    settle(&mut g);
    let top = put(&mut g, p, "Grizzly Bears", Zone::Library);
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Graveyard);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 2];
    act(&mut g, activation(god, 0));
    additional(&mut g, top);
    pay_if_offered(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Exile);
    assert_eq!(g.hand_count(p), 1);
}

#[test]
fn both_voyage_routes_choose_a_type_with_distinct_limits_and_return_upon_the_tide_checks_the_entrant()
 {
    let p = Player::P0;
    for foretold in [false, true] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Haunting Voyage", Zone::Hand);
        let elves =
            std::array::from_fn::<_, 3, _>(|_| put(&mut g, p, "Llanowar Elves", Zone::Graveyard));
        let bear = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
        if foretold {
            foretell_for_next_turn(&mut g, spell, [0, 0, 2, 0, 0, 5]);
            pay(&mut g);
        } else {
            cast(&mut g, spell, None);
        }
        pass_pair(&mut g);
        act(
            &mut g,
            Action::ChooseCreatureType {
                creature_type: CreatureType::from_name("Elf").unwrap(),
            },
        );
        if !foretold {
            for id in &elves[..2] {
                let object = g.object_ref(*id);
                act(&mut g, Action::SelectGraveyardReturn { object });
            }
        }
        settle(&mut g);
        assert_eq!(
            elves
                .iter()
                .filter(|id| g.object_view(**id).zone == Zone::Battlefield)
                .count(),
            if foretold { 3 } else { 2 }
        );
        assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    }
    for (name, count) in [("Llanowar Elves", 2), ("Grizzly Bears", 0)] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Return Upon the Tide", Zone::Hand);
        let subject = put(&mut g, p, name, Zone::Graveyard);
        foretell_for_next_turn(&mut g, spell, [0, 0, 1, 0, 0, 3]);
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(subject),
            },
        );
        finish_targets(&mut g);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(subject).zone, Zone::Battlefield);
        assert_eq!(factory_tokens(&g, p, 5310).len(), count);
    }
}

#[test]
fn poison_scry_is_private_and_depends_on_foretell_even_if_the_target_survives() {
    let p = Player::P1;
    for marked in [false, true] {
        let mut g = scenario(p);
        let cup = put(&mut g, p, "Poison the Cup", Zone::Hand);
        let target = put(&mut g, p.other(), "Darksteel Colossus", Zone::Battlefield);
        if marked {
            foretell_for_next_turn(&mut g, cup, [0, 0, 1, 0, 0, 1]);
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(target),
                },
            );
            finish_targets(&mut g);
            pay(&mut g);
        } else {
            cast(&mut g, cup, Some(Target::Card(target)));
        }
        pass_pair(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Battlefield);
        let choice = g.observe(p).library_choice;
        assert_eq!(
            choice.as_ref().map(|c| c.remaining.len()),
            marked.then_some(2)
        );
        assert!(g.observe(p.other()).library_choice.is_none());
        if let Some(choice) = choice {
            for card in choice.remaining {
                act(
                    &mut g,
                    Action::ArrangeLibrary {
                        card: card.id,
                        destination: LibraryDestination::Bottom,
                    },
                );
            }
        }
    }
}

#[test]
fn raising_two_cards_demands_a_shared_creature_type_and_the_single_mode_accepts_either() {
    let p = Player::P1;
    for mode in [0, 1] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Raise the Draugr", Zone::Hand);
        let a = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
        let b = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
        let c = put(&mut g, p, "Hill Giant", Zone::Graveyard);
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, Action::ChooseMode { mode });
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(a),
            },
        );
        if mode == 1 {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(c),
                },
            );
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(b),
                },
            );
        }
        finish_targets(&mut g);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(a).zone, Zone::Hand);
        assert_eq!(
            g.object_view(b).zone,
            if mode == 1 {
                Zone::Hand
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(g.object_view(c).zone, Zone::Graveyard);
    }
}

#[test]
fn tergrids_shadow_sacrifices_both_sides_together_and_rise_only_counts_physical_deaths() {
    let p = Player::P1;
    let mut g = scenario(p);
    let shadow = put(&mut g, p, "Tergrid's Shadow", Zone::Hand);
    let rise = put(&mut g, p, "Rise of the Dread Marn", Zone::Hand);
    let friendly = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.create_tokens(p, Card::from_catalogue_id(9298), 1, false);
    let token = factory_tokens(&g, p, 9298)[0];
    let enemies =
        std::array::from_fn::<_, 2, _>(|_| put(&mut g, p.other(), "Hill Giant", Zone::Battlefield));
    cast(&mut g, shadow, None);
    pass_pair(&mut g);
    for id in [friendly, token] {
        resolution_object(&mut g, id);
    }
    assert_eq!(g.object_view(friendly).zone, Zone::Battlefield);
    for id in enemies {
        resolution_object(&mut g, id);
    }
    settle(&mut g);
    assert_eq!(g.observe(p).nontoken_creatures_died_this_turn, 3);
    cast(&mut g, rise, None);
    settle(&mut g);
    assert_eq!(factory_tokens(&g, p, 9298).len(), 3);
}

#[test]
fn skull_raid_draws_the_shortfall_and_weigh_down_exiles_a_creature_as_payment() {
    let p = Player::P0;
    for held in 0..=2 {
        let mut g = scenario(p);
        let raid = put(&mut g, p, "Skull Raid", Zone::Hand);
        let victims: Vec<_> = (0..held)
            .map(|_| put(&mut g, p.other(), "Mountain", Zone::Hand))
            .collect();
        cast(&mut g, raid, Some(Target::Player(p.other())));
        pass_pair(&mut g);
        for id in victims {
            if g.object_view(id).zone == Zone::Hand {
                act(&mut g, Action::Discard { card: id });
            }
        }
        settle(&mut g);
        assert_eq!(g.hand_count(p), 2 - held);
        assert_eq!(g.hand_count(p.other()), 0);
    }
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Weigh Down", Zone::Hand);
    let body = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let target = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    finish_targets(&mut g);
    additional(&mut g, body);
    pay_if_offered(&mut g);
    assert_eq!(g.object_view(body).zone, Zone::Exile);
    settle(&mut g);
    assert_eq!(stats(&g, target), (1, 1));
}
