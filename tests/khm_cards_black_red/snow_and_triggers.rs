use super::*;

fn snow_mana(g: &mut Game, source: CardId, production: Mana) {
    choose(
        g,
        |a| matches!(a,Action::ActivateMana {card,production:p,..} if *card==source && *p==production),
    );
}

#[test]
fn the_necromancer_marks_the_opponents_card_and_only_snow_mana_can_change_color_for_it() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Draugr Necromancer", Zone::Battlefield);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Exile);
    assert_eq!(g.counter_count(bear, CounterKind::Ice), 1);
    g.state.players[p.index()].mana = [0, 2, 0, 0, 0, 0];
    reject(&mut g, Action::AnnounceExile { card: bear });
    g.create_tokens(p, Card::from_catalogue_id(9303), 1, false);
    let source = factory_tokens(&g, p, 9303)[0];
    act(&mut g, Action::AnnounceExile { card: bear });
    snow_mana(&mut g, source, [0, 1, 0, 0, 0, 0]);
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 2, 0, 0, 0, 0],
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Battlefield);
    assert_eq!(g.object_view(bear).controller, p);
}

#[test]
fn dream_devourer_grants_foretell_to_the_hand_and_the_reduced_cost_survives_its_departure() {
    let p = Player::P1;
    let mut g = scenario(p);
    let demon = put(&mut g, p, "Dream Devourer", Zone::Battlefield);
    let divination = put(&mut g, p, "Divination", Zone::Hand);
    let forest = put(&mut g, p, "Forest", Zone::Hand);
    let object = g.object_ref(forest);
    reject(&mut g, Action::AnnounceForetell { object });
    let object = g.object_ref(divination);
    act(&mut g, Action::AnnounceForetell { object });
    choose(&mut g, |a| matches!(a, Action::PayForetell { .. }));
    settle(&mut g);
    assert_eq!(stats(&g, demon), (2, 3));
    assert!(
        !g.observe(p.other())
            .objects
            .iter()
            .any(|o| o.id == divination)
    );
    let object = g.object_ref(divination);
    reject(
        &mut g,
        Action::AnnounceForetold {
            object,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    g.move_object(demon, Zone::Graveyard);
    for _ in 0..2 {
        g.begin_step(Step::End);
        pass_pair(&mut g);
    }
    g.begin_step(Step::Main1);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    act(
        &mut g,
        Action::AnnounceForetold {
            object,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(divination).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
}

#[test]
fn hailstorm_needs_two_snow_mana_and_the_priest_counts_only_its_controllers_snow_lands() {
    let p = Player::P1;
    let mut g = scenario(p);
    let angel = put(&mut g, p, "Hailstorm Valkyrie", Zone::Battlefield);
    assert!(
        g.object_view(angel)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    g.state.players[p.index()].mana = [8; 6];
    g.create_tokens(p, Card::from_catalogue_id(9303), 1, false);
    reject(&mut g, activation(angel, 0));
    g.create_tokens(p, Card::from_catalogue_id(9303), 1, false);
    let sources = factory_tokens(&g, p, 9303);
    for source in sources {
        snow_mana(&mut g, source, [0, 1, 0, 0, 0, 0]);
    }
    act(&mut g, activation(angel, 0));
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 2, 0, 0, 0, 0],
        },
    );
    settle(&mut g);
    assert_eq!(stats(&g, angel), (4, 4));
    let priest = put(&mut g, p, "Priest of the Haunted Edge", Zone::Battlefield);
    let target = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    put(&mut g, p, "Snow-Covered Forest", Zone::Battlefield);
    put(&mut g, p, "Snow-Covered Forest", Zone::Battlefield);
    put(&mut g, p, "Mountain", Zone::Battlefield);
    put(&mut g, p.other(), "Snow-Covered Forest", Zone::Battlefield);
    activate(&mut g, priest, 0, &[Target::Card(target)]);
    assert_eq!(g.object_view(priest).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, target), (2, 2));
}

#[test]
fn the_jarl_checks_opposing_damage_and_the_kennel_master_can_protect_either_seats_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let our = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    let unhurt = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(other)));
    settle(&mut g);
    let mut jarl_branch = g.clone();
    let jarl = put(&mut jarl_branch, p, "Jarl of the Forsaken", Zone::Hand);
    cast(&mut jarl_branch, jarl, None);
    pass_pair(&mut jarl_branch);
    for id in [our, unhurt] {
        reject(
            &mut jarl_branch,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    act(
        &mut jarl_branch,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    finish_targets(&mut jarl_branch);
    settle(&mut jarl_branch);
    assert_eq!(jarl_branch.object_view(other).zone, Zone::Graveyard);
    assert!(
        jarl_branch
            .object_view(jarl)
            .keywords
            .contains(Keywords::FLASH)
    );
    let kennel = put(&mut g, p, "Karfell Kennel-Master", Zone::Hand);
    cast(&mut g, kennel, None);
    pass_pair(&mut g);
    let mut nobody = g.clone();
    act(&mut nobody, Action::FinishTargets);
    settle(&mut nobody);
    assert_eq!(stats(&nobody, our), (3, 3));
    for id in [our, other] {
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    finish_targets(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, our), (4, 3));
    assert_eq!(stats(&g, other), (5, 4));
    assert!(
        g.object_view(other)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}

#[test]
fn the_sage_and_ravager_count_one_largest_shared_type_group_at_resolution() {
    let p = Player::P1;
    for name in ["Skemfar Shadowsage", "Basalt Ravager"] {
        let mut g = scenario(p);
        put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let late = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let spell = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, spell, None);
        pass_pair(&mut g);
        if name == "Skemfar Shadowsage" {
            for mode in [0, 1] {
                let mut b = g.clone();
                act(&mut b, Action::ChooseMode { mode });
                if mode == 0 {
                    b.move_object(late, Zone::Graveyard);
                }
                settle(&mut b);
                assert_eq!(
                    b.state.players[p.index()].life,
                    if mode == 1 { 22 } else { 20 }
                );
                assert_eq!(
                    b.state.players[p.other().index()].life,
                    if mode == 0 { 19 } else { 20 }
                );
            }
        } else {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(p.other()),
                },
            );
            finish_targets(&mut g);
            settle(&mut g);
            assert_eq!(g.state.players[p.other().index()].life, 18);
        }
    }
}

#[test]
fn battle_mammoth_may_draw_for_an_opponents_target_but_ignores_its_controllers_spell() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mammoth = put(&mut g, p, "Battle Mammoth", Zone::Hand);
    foretell_for_next_turn(&mut g, mammoth, [0, 0, 0, 0, 2, 2]);
    pay(&mut g);
    settle(&mut g);
    let own = put(&mut g, p, "Shock", Zone::Hand);
    g.state.players[p.index()].mana[3] = 1;
    cast(&mut g, own, Some(Target::Card(mammoth)));
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    let other = put(&mut g, p.other(), "Shock", Zone::Hand);
    g.state.players[p.other().index()].mana[3] = 1;
    act(&mut g, Action::Pass);
    cast(&mut g, other, Some(Target::Card(mammoth)));
    pass_pair(&mut g);
    let before = g.hand_count(p);
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.hand_count(p), before);
    act(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.hand_count(p), before + 1);
}

#[test]
fn blessing_distributes_without_targets_and_draws_using_power_after_counters_are_placed() {
    let p = Player::P1;
    let mut g = scenario(p);
    g.create_tokens(p, Card::from_catalogue_id(9303), 2, false);
    let a = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let b = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let blessing = put(&mut g, p, "Blessing of Frost", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    for source in factory_tokens(&g, p, 9303) {
        snow_mana(&mut g, source, [0, 0, 0, 0, 1, 0]);
    }
    cast(&mut g, blessing, None);
    pass_pair(&mut g);
    let invalid = g.object_ref(enemy);
    reject(&mut g, Action::ChooseEffectObject { object: invalid });
    for id in [a, b] {
        resolution_object(&mut g, id);
    }
    settle(&mut g);
    assert_eq!(stats(&g, a), (4, 4));
    assert_eq!(stats(&g, b), (4, 4));
    assert_eq!(g.hand_count(p), 2);
}
