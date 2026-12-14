use super::*;

#[test]
fn optional_equipment_payments_make_the_right_bearer_and_equip_can_move_the_bonus() {
    let p = Player::P0;
    for (name, token, final_stats, keyword) in [
        ("Draugr's Helm", 9298, (4, 4), Keywords::MENACE),
        ("Dwarven Hammer", 9300, (5, 1), Keywords::TRAMPLE),
    ] {
        let mut g = scenario(p);
        let equipment = put(&mut g, p, name, Zone::Hand);
        let friend = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        cast(&mut g, equipment, None);
        pass_pair(&mut g);
        pass_pair(&mut g);
        let mut declined = g.clone();
        act(&mut declined, Action::DeclineResolutionMana);
        assert!(factory_tokens(&declined, p, token).is_empty());
        assert!(declined.object_view(equipment).attached_to.is_none());
        choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
        settle(&mut g);
        let bearer = factory_tokens(&g, p, token)[0];
        assert_eq!(
            g.object_view(equipment).attached_to,
            Some(g.object_ref(bearer))
        );
        assert_eq!(stats(&g, bearer), final_stats);
        assert!(g.object_view(bearer).keywords.contains(keyword));
        activate(&mut g, equipment, 0, &[Target::Card(friend)]);
        settle(&mut g);
        assert_eq!(
            g.object_view(equipment).attached_to,
            Some(g.object_ref(friend))
        );
        assert!(!g.object_view(bearer).keywords.contains(keyword));
        assert!(g.object_view(friend).keywords.contains(keyword));
    }
}

#[test]
fn each_rune_draws_then_grants_its_own_bonus_either_directly_or_through_equipment() {
    let p = Player::P1;
    for (rune, kw, bonus) in [
        ("Rune of Mortality", Keywords::DEATHTOUCH, 0),
        ("Rune of Speed", Keywords::HASTE, 1),
    ] {
        for gear in [false, true] {
            let mut g = scenario(p);
            let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
            let next = put(&mut g, p, "Hill Giant", Zone::Battlefield);
            let helm = put(&mut g, p, "Tormentor's Helm", Zone::Battlefield);
            if gear {
                activate(&mut g, helm, 0, &[Target::Card(bear)]);
                settle(&mut g);
            }
            let card = put(&mut g, p, rune, Zone::Hand);
            cast(
                &mut g,
                card,
                Some(Target::Card(if gear { helm } else { bear })),
            );
            settle(&mut g);
            assert_eq!(g.hand_count(p), 1);
            assert!(g.object_view(bear).keywords.contains(kw));
            let from_helm = i128::from(gear);
            assert_eq!(stats(&g, bear), (2 + from_helm + bonus, 2 + from_helm));
            if gear {
                activate(&mut g, helm, 0, &[Target::Card(next)]);
                settle(&mut g);
                assert!(!g.object_view(bear).keywords.contains(kw));
                assert!(g.object_view(next).keywords.contains(kw));
                assert_eq!(stats(&g, next), (4 + bonus, 4));
            }
        }
    }
}

#[test]
fn withercrown_sets_only_base_power_and_the_creatures_controller_makes_the_upkeep_choice() {
    let p = Player::P0;
    let mut g = scenario(p);
    let target = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let card = put(&mut g, p, "Withercrown", Zone::Hand);
    g.add_counter(target, CounterKind::PlusOne, 1);
    cast(&mut g, card, Some(Target::Card(target)));
    settle(&mut g);
    assert_eq!(stats(&g, target), (1, 4));
    g.begin_step(Step::End);
    pass_pair(&mut g);
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(p.other()));
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert_eq!(decline.state.players[p.other().index()].life, 19);
    assert_eq!(decline.object_view(target).zone, Zone::Battlefield);
    resolution_object(&mut g, target);
    settle(&mut g);
    assert_eq!(g.object_view(target).zone, Zone::Graveyard);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
}

#[test]
fn reckless_crew_counts_vehicles_and_equipment_and_each_entrant_may_take_one() {
    let p = Player::P0;
    let mut g = scenario(p);
    let helm = put(&mut g, p, "Tormentor's Helm", Zone::Battlefield);
    put(&mut g, p, "Mobile Homestead", Zone::Battlefield);
    let card = put(&mut g, p, "Reckless Crew", Zone::Hand);
    cast(&mut g, card, None);
    pass_pair(&mut g);
    let entrants = factory_tokens(&g, p, 9300);
    assert_eq!(entrants.len(), 2);
    let one = Action::ChooseEquipmentAttachment {
        equipment: Some(g.object_ref(helm)),
    };
    let mut decline = g.clone();
    act(
        &mut decline,
        Action::ChooseEquipmentAttachment { equipment: None },
    );
    act(
        &mut decline,
        Action::ChooseEquipmentAttachment { equipment: None },
    );
    assert!(decline.object_view(helm).attached_to.is_none());
    branch(&mut g, one.clone());
    if g.observe(p).equipment_attachment.is_some() {
        reject(&mut g, one);
        act(
            &mut g,
            Action::ChooseEquipmentAttachment { equipment: None },
        );
    }
    settle(&mut g);
    assert_eq!(
        g.object_view(helm).attached_to,
        Some(g.object_ref(entrants[0]))
    );
}

#[test]
fn blocking_the_helms_bearer_damages_the_defender_and_shackles_can_destroy_only_its_own_attachment()
{
    let p = Player::P1;
    let mut g = scenario(p);
    let bearer = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let helmet = put(&mut g, p.other(), "Tormentor's Helm", Zone::Battlefield);
    let unrelated = put(&mut g, p, "Tormentor's Helm", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(helmet), g.object_ref(bearer)));
    g.state.objects[bearer as usize].tapped = true;
    let spell = put(&mut g, p, "Shackles of Treachery", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(bearer)));
    settle(&mut g);
    assert_eq!(g.object_view(bearer).controller, p);
    assert!(!g.object_view(bearer).tapped);
    assert!(g.object_view(bearer).keywords.contains(Keywords::HASTE));
    let blocker = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    declare(&mut g, bearer);
    pass_pair(&mut g);
    act(
        &mut g,
        Action::Block {
            blocker,
            attacker: bearer,
        },
    );
    act(&mut g, Action::FinishBlockers);
    // Helm's triggered ability makes the stolen bearer deal the damage.
    pass_pair(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 19);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(unrelated),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(helmet),
        },
    );
    finish_targets(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(helmet).zone, Zone::Graveyard);
    assert_eq!(g.object_view(unrelated).zone, Zone::Battlefield);
}

#[test]
fn toralfs_excess_uses_the_exact_victim_and_the_other_face_can_be_thrown_by_a_legend() {
    let p = Player::P0;
    let mut g = scenario(p);
    let god = put(&mut g, p, "Toralf, God of Fury", Zone::Battlefield);
    let victim = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let bolt = put(&mut g, p, "Demon Bolt", Zone::Hand);
    cast(&mut g, bolt, Some(Target::Card(victim)));
    pass_pair(&mut g);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    finish_targets(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    assert!(g.object_view(god).keywords.contains(Keywords::TRAMPLE));
    let second = put(&mut g, p, "Toralf, God of Fury", Zone::Hand);
    act(&mut g, Action::AnnounceBack { card: second });
    pay(&mut g);
    settle(&mut g);
    activate(&mut g, second, 1, &[Target::Card(god)]);
    settle(&mut g);
    assert_eq!(stats(&g, god), (8, 4));
    let grantor = g.object_ref(second);
    act(
        &mut g,
        Action::AnnounceAttachedAbility {
            grantor,
            ability: 0,
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    finish_targets(&mut g);
    pay(&mut g);
    assert!(g.object_view(god).tapped);
    assert!(g.object_view(second).attached_to.is_none());
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 15);
    assert_eq!(g.object_view(second).zone, Zone::Hand);
}

#[test]
fn arachnoform_gives_the_creature_new_types_and_reach_until_the_aura_leaves() {
    let p = Player::P1;
    let mut g = scenario(p);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut g, p, "Arachnoform", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (4, 4));
    assert!(g.object_view(bear).keywords.contains(Keywords::REACH));
    assert!(g.has_subtype(bear, "Dwarf") && g.has_subtype(bear, "Giant"));
    g.move_object(aura, Zone::Graveyard);
    assert_eq!(stats(&g, bear), (2, 2));
    assert!(!g.has_subtype(bear, "Dwarf") && g.has_subtype(bear, "Bear"));
}
