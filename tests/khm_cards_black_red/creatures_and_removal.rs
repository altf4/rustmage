use super::*;

#[test]
fn crippling_fear_spares_the_chosen_type_and_does_not_modify_later_creatures() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let angel = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    let spell = put(&mut g, p, "Crippling Fear", Zone::Hand);
    cast(&mut g, spell, None);
    pass_pair(&mut g);
    branch(
        &mut g,
        Action::ChooseCreatureType {
            creature_type: CreatureType::from_name("Bear").unwrap(),
        },
    );
    assert_eq!(stats(&g, bear), (2, 2));
    assert_eq!(g.object_view(giant).zone, Zone::Graveyard);
    assert_eq!(stats(&g, angel), (1, 1));
    let late = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    assert_eq!(stats(&g, late), (3, 3));
}

#[test]
fn the_two_berserkers_distinguish_power_at_death_from_membership_in_the_subtype_union() {
    let p = Player::P1;
    for power_three in [false, true] {
        let mut g = scenario(p);
        put(&mut g, p, "Skemfar Avenger", Zone::Battlefield);
        let berserker = put(&mut g, p, "Deathknell Berserker", Zone::Battlefield);
        if power_three {
            g.add_counter(berserker, CounterKind::PlusOne, 1);
        }
        let removal = put(&mut g, p, "Murder", Zone::Hand);
        cast(&mut g, removal, Some(Target::Card(berserker)));
        settle_choices(&mut g);
        assert_eq!(g.hand_count(p), 1);
        assert_eq!(g.state.players[p.index()].life, 19);
        let tokens = factory_tokens(&g, p, 9298);
        assert_eq!(tokens.len(), usize::from(power_three));
        if let Some(&zombie) = tokens.first() {
            assert_eq!(stats(&g, zombie), (2, 2));
            assert!(g.has_subtype(zombie, "Berserker"));
            let next = put(&mut g, p, "Murder", Zone::Hand);
            cast(&mut g, next, Some(Target::Card(zombie)));
            settle(&mut g);
            assert_eq!(g.state.players[p.index()].life, 19);
        }
    }
}

#[test]
fn elderfang_and_dogged_pursuit_affect_only_the_other_players_hand_and_life() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Dogged Pursuit", Zone::Battlefield);
    let first = put(&mut g, p.other(), "Island", Zone::Hand);
    let second = put(&mut g, p.other(), "Mountain", Zone::Hand);
    let elf = put(&mut g, p, "Elderfang Disciple", Zone::Hand);
    cast(&mut g, elf, None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(p.other()));
    assert!(
        !g.observe(p)
            .objects
            .iter()
            .any(|view| view.id == first || view.id == second)
    );
    act(&mut g, Action::Discard { card: second });
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Hand);
    assert_eq!(g.object_view(second).zone, Zone::Graveyard);
    g.begin_step(Step::End);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 21);
    assert_eq!(g.state.players[p.other().index()].life, 19);
}

#[test]
fn the_imp_remembers_only_the_second_spell_and_the_cleric_mills_both_players() {
    let p = Player::P0;
    let mut g = scenario(p);
    let pet = put(&mut g, p, "Infernal Pet", Zone::Battlefield);
    let cleric = put(&mut g, p, "Koma's Faithful", Zone::Battlefield);
    assert!(g.object_view(cleric).keywords.contains(Keywords::LIFELINK));
    for (ordinal, expected) in [(1, (2, 2)), (2, (3, 3)), (3, (3, 3))] {
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        cast(
            &mut g,
            spell,
            Some(if ordinal == 3 {
                Target::Card(cleric)
            } else {
                Target::Player(p.other())
            }),
        );
        settle(&mut g);
        assert_eq!(stats(&g, pet), expected);
        assert_eq!(
            g.object_view(pet).keywords.contains(Keywords::FLYING),
            ordinal >= 2
        );
    }
    assert_eq!(g.object_view(cleric).zone, Zone::Graveyard);
    for player in [p, p.other()] {
        assert_eq!(g.state.players[player.index()].library.len(), 5);
    }
    g.begin_step(Step::End);
    pass_pair(&mut g);
    assert_eq!(stats(&g, pet), (3, 3));
    assert!(!g.object_view(pet).keywords.contains(Keywords::FLYING));
}

#[test]
fn demon_bolt_cast_for_red_damages_a_walker_and_the_serpent_exiles_a_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bolt = put(&mut g, p, "Demon Bolt", Zone::Hand);
    let angel = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    let walker = put(&mut g, p.other(), "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 6);
    foretell_for_next_turn(&mut g, bolt, [0, 0, 0, 1, 0, 0]);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(walker),
        },
    );
    finish_targets(&mut g);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(walker).counters.loyalty, 2);
    let serpent = put(&mut g, p, "Feed the Serpent", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 2, 0, 0, 2];
    act(&mut g, Action::AnnounceCast { card: serpent });
    for id in [angel, walker] {
        assert!(g.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Card(id)
        }));
    }
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(angel),
        },
    );
    finish_targets(&mut g);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(angel).zone, Zone::Exile);
}

#[test]
fn frosts_damage_changes_at_three_controlled_snow_permanents_and_the_draugr_requires_snow_mana() {
    let p = Player::P0;
    let mut g = scenario(p);
    let zombie = put(&mut g, p, "Grim Draugr", Zone::Battlefield);
    put(&mut g, p, "Grim Draugr", Zone::Battlefield);
    put(&mut g, p.other(), "Grim Draugr", Zone::Battlefield);
    let angel = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    let spell = put(&mut g, p, "Frost Bite", Zone::Hand);
    let mut two = g.clone();
    cast(&mut two, spell, Some(Target::Card(angel)));
    settle(&mut two);
    assert_eq!(two.object_view(angel).damage, 2);
    reject(&mut g, activation(zombie, 0));
    g.create_tokens(p, Card::from_catalogue_id(9303), 1, false);
    let landless = factory_tokens(&g, p, 9303)[0];
    cast(&mut g, spell, Some(Target::Card(angel)));
    settle(&mut g);
    assert_eq!(g.object_view(angel).damage, 3);
    choose(
        &mut g,
        |a| matches!(a, Action::ActivateMana { card, .. } if *card == landless),
    );
    activate(&mut g, zombie, 0, &[]);
    settle(&mut g);
    assert_eq!(stats(&g, zombie), (4, 2));
    assert!(g.object_view(zombie).keywords.contains(Keywords::MENACE));
}

#[test]
fn two_new_hasty_creatures_attack_and_the_reaper_keeps_both_combat_keywords() {
    let p = Player::P1;
    for name in ["Vengeful Reaper", "Breakneck Berserker"] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Hand);
        if name == "Vengeful Reaper" {
            foretell_for_next_turn(&mut g, source, [0, 0, 1, 0, 0, 1]);
            pay(&mut g);
        } else {
            cast(&mut g, source, None);
        }
        settle(&mut g);
        assert!(g.object_view(source).keywords.contains(Keywords::HASTE));
        declare(&mut g, source);
        assert!(
            g.state
                .attackers
                .iter()
                .any(|attacker| attacker.card == source)
        );
        if name == "Vengeful Reaper" {
            assert!(
                g.object_view(source)
                    .keywords
                    .contains(Keywords::DEATHTOUCH.union(Keywords::FLYING))
            );
        } else {
            assert_eq!(stats(&g, source), (3, 2));
        }
    }
}

#[test]
fn calamity_doubles_its_own_combat_damage_and_the_hulk_needs_another_blocker() {
    let p = Player::P0;
    let mut g = scenario(p);
    let giant = put(&mut g, p, "Calamity Bearer", Zone::Battlefield);
    let hulk = put(&mut g, p.other(), "Craven Hulk", Zone::Battlefield);
    declare(&mut g, giant);
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::Block {
            blocker: hulk,
            attacker: giant,
        },
    );
    let mut unblocked = g.clone();
    act(&mut unblocked, Action::FinishBlockers);
    for _ in 0..8 {
        if unblocked.state.players[p.other().index()].life < 20 {
            break;
        }
        if let Some(range) = unblocked.damage_assignment_range() {
            act(
                &mut unblocked,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        } else {
            act(&mut unblocked, Action::Pass);
        }
    }
    assert_eq!(unblocked.state.players[p.other().index()].life, 14);
    let friend = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    act(
        &mut g,
        Action::Block {
            blocker: hulk,
            attacker: giant,
        },
    );
    reject(&mut g, Action::FinishBlockers);
    act(
        &mut g,
        Action::Block {
            blocker: friend,
            attacker: giant,
        },
    );
    act(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.blocks, [(hulk, giant), (friend, giant)]);
}
