use super::*;
fn resolve(g: &mut Game, choice: impl Fn(&Action) -> bool) {
    for _ in 0..80 {
        if g.state.pending == Pending::Priority
            && g.state.stack.is_empty()
            && g.state.resolving.is_none()
        {
            return;
        }
        choose(g, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. }) || choice(a)
        });
    }
    panic!("unsettled");
}
fn tokens(g: &Game, subtype: &str) -> Vec<CardId> {
    (0..g.state.objects.len() as CardId)
        .filter(|&id| {
            g.object_view(id).zone == Zone::Battlefield
                && g.object_view(id).is_token()
                && g.has_subtype(id, subtype)
        })
        .collect()
}

#[test]
fn brides_gown_follows_the_named_equipment_on_a_creature_its_controller_controls() {
    let p = Player::P0;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let helper = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let rival = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let gown = put(&mut g, p, "Bride's Gown", Zone::Battlefield);
    let finery = put(&mut g, p.other(), "Groom's Finery", Zone::Battlefield);
    act(&mut g, activate(gown, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(rival),
        },
    );
    target_card(&mut g, own);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, own), (4, 2));
    for (bearer, bonus) in [(helper, true), (rival, false)] {
        g.state.objects[finery as usize].attached_to = Some(g.object_ref(bearer));
        assert_eq!(stats(&g, own), (4, if bonus { 4 } else { 2 }));
        assert_eq!(
            g.object_view(own).keywords.contains(Keywords::FIRST_STRIKE),
            bonus
        );
        if bonus {
            let mut blanked = g.clone();
            let blank = put(&mut blanked, p, "Tamiyo's Compleation", Zone::Hand);
            cast(&mut blanked, blank, Some(Target::Card(gown)));
            act(&mut blanked, Action::Pass);
            act(&mut blanked, Action::Pass);
            assert_eq!(
                blanked.object_view(gown).attached_to,
                Some(blanked.object_ref(own))
            );
            assert_eq!(stats(&blanked, own), (2, 2));
            assert!(
                !blanked
                    .object_view(own)
                    .keywords
                    .contains(Keywords::FIRST_STRIKE)
            );
            settle(&mut blanked);
            assert_eq!(blanked.object_view(gown).attached_to, None);
            assert_eq!(stats(&blanked, own), (2, 2));
        }
    }
}

#[test]
fn cemetery_cards_link_a_graveyard_card_to_a_human_token_or_a_private_library_cast() {
    let p = Player::P0;
    let mut g = scenario(p);
    let protector = put(&mut g, p, "Cemetery Protector", Zone::Hand);
    let island = put(&mut g, p.other(), "Island", Zone::Graveyard);
    cast(&mut g, protector, None);
    resolve(
        &mut g,
        |a| matches!(a,Action::SelectResolutionExile{object}if object.card==island),
    );
    assert_eq!(g.object_view(island).zone, Zone::Exile);
    let forest = put(&mut g, p, "Forest", Zone::Hand);
    act(&mut g, Action::PlayLand { card: forest });
    settle(&mut g);
    let humans = tokens(&g, "Human");
    assert_eq!(humans.len(), 1);
    assert_eq!(
        (stats(&g, humans[0]), g.object_view(humans[0]).colors),
        ((1, 1), 1)
    );
    assert!(g.object_view(protector).keywords.contains(Keywords::FLASH));
    let mut g = scenario(p);
    let source = put(&mut g, p, "Cemetery Illuminator", Zone::Hand);
    let grave = put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
    let top = put(&mut g, p, "Bear Cub", Zone::Library);
    cast(&mut g, source, None);
    resolve(
        &mut g,
        |a| matches!(a,Action::SelectResolutionExile{object}if object.card==grave),
    );
    assert!(g.object_view(source).keywords.contains(Keywords::FLYING));
    assert_eq!(
        g.observe(p).known_library_top[p.index()].unwrap().object,
        g.object_ref(top)
    );
    assert!(g.observe(p.other()).known_library_top[p.index()].is_none());
    choose(
        &mut g,
        |a| matches!(a,Action::AnnounceLibraryTop{object,face:CastFace::Normal,..}if object.card==top),
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Battlefield);
    let other = put(&mut g, p, "Bear Cub", Zone::Library);
    assert!(
        !g.legal_actions()
            .iter()
            .any(|a| matches!(a,Action::AnnounceLibraryTop{object,..}if object.card==other))
    );
    let enemy = put(&mut g, p.other(), "Short Bow", Zone::Graveyard);
    g.state.objects[source as usize].summoning_sick = false;
    begin_attack(&mut g, &[source]);
    resolve(
        &mut g,
        |a| matches!(a,Action::SelectResolutionExile{object}if object.card==enemy),
    );
    assert_eq!(g.object_view(enemy).zone, Zone::Exile);
}

#[test]
fn circle_exiles_an_opposing_small_creature_and_gains_life_for_the_matching_vampire() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Circle of Confinement", Zone::Hand);
    let bat = put(&mut g, p.other(), "Vampire Nighthawk", Zone::Battlefield);
    let big = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    cast(&mut g, source, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    for id in [big, own] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    choose_trigger_target(&mut g, Target::Card(bat));
    settle(&mut g);
    assert_eq!(g.object_view(bat).zone, Zone::Exile);
    g.state.active = p.other();
    g.state.priority = p.other();
    for (name, life) in [("Vampire Interloper", 20), ("Vampire Nighthawk", 22)] {
        let other = put(&mut g, p.other(), name, Zone::Hand);
        cast(&mut g, other, None);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, life);
    }
    g.move_object(source, Zone::Hand);
    assert_eq!(g.object_view(bat).zone, Zone::Battlefield);
}

#[test]
fn fleeting_spirit_exiles_three_for_first_strike_or_discards_to_blink() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Fleeting Spirit", Zone::Battlefield);
    let a = put(&mut g, p, "Forest", Zone::Graveyard);
    let b = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    reject(&mut g, activate(source, 0));
    let c = put(&mut g, p, "Short Bow", Zone::Graveyard);
    act(&mut g, activate(source, 0));
    for id in [a, b, c] {
        let object = g.object_ref(id);
        act(&mut g, Action::ChooseAdditionalCost { object });
    }
    pay(&mut g);
    settle(&mut g);
    assert!(
        g.object_view(source)
            .keywords
            .contains(Keywords::FIRST_STRIKE)
    );
    for id in [a, b, c] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    let card = put(&mut g, p, "Island", Zone::Hand);
    act(&mut g, activate(source, 1));
    let object = g.object_ref(card);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(g.object_view(source).zone, Zone::Exile);
    g.begin_step(Step::End);
    g.give_priority();
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Battlefield);
    assert!(
        !g.object_view(source)
            .keywords
            .contains(Keywords::FIRST_STRIKE)
    );
}

#[test]
fn hallowed_haunting_creates_spirit_clerics_and_grants_flight_and_vigilance_at_seven() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Hallowed Haunting", Zone::Battlefield);
    let cub = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, p, "Sigarda's Summons", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    let spirit = tokens(&g, "Spirit")[0];
    assert!(g.has_subtype(spirit, "Cleric"));
    assert_eq!(stats(&g, spirit), (1, 1));
    let core = put(&mut g, p, "Firdoch Core", Zone::Battlefield);
    assert_eq!(g.object_view(core).kinds & 1, 0);
    assert_eq!(stats(&g, spirit), (2, 2));
    g.move_object(core, Zone::Hand);
    for _ in 0..4 {
        put(&mut g, p, "Sigarda's Summons", Zone::Battlefield);
    }
    assert!(!g.object_view(cub).keywords.contains(Keywords::FLYING));
    let seventh = put(&mut g, p, "Sigarda's Summons", Zone::Battlefield);
    assert!(
        g.object_view(cub)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    g.move_object(seventh, Zone::Hand);
    assert!(!g.object_view(cub).keywords.contains(Keywords::VIGILANCE));
}

#[test]
fn hopeful_initiate_can_remove_two_counters_from_different_creatures() {
    let p = Player::P1;
    let mut g = scenario(p);
    let init = put(&mut g, p, "Hopeful Initiate", Zone::Battlefield);
    let cub = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let art = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    begin_attack(&mut g, &[init, cub]);
    settle(&mut g);
    assert_eq!(g.counter_count(init, CounterKind::PlusOne), 1);
    reject(&mut g, activate(init, 0));
    g.add_counter(cub, CounterKind::PlusOne, 1);
    act(&mut g, activate(init, 0));
    target_card(&mut g, art);
    for id in [cub, init] {
        let object = g.object_ref(id);
        act(
            &mut g,
            Action::ChooseCreatureCounterCost {
                object,
                counter: CounterKind::PlusOne,
            },
        );
    }
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(art).zone, Zone::Graveyard);
    for id in [cub, init] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 0);
    }
}

#[test]
fn savior_trains_exiles_from_either_zone_and_returns_the_cards_to_their_owners() {
    let p = Player::P0;
    for zone in [Zone::Graveyard, Zone::Battlefield] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Savior of Ollenbock", Zone::Battlefield);
        let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let victim = put(&mut g, p.other(), "Bear Cub", zone);
        begin_attack(&mut g, &[source, giant]);
        choose_trigger_target(&mut g, Target::Card(victim));
        settle(&mut g);
        assert_eq!(g.counter_count(source, CounterKind::PlusOne), 1);
        assert_eq!(g.object_view(victim).zone, Zone::Exile);
        g.move_object(source, Zone::Hand);
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(
            (g.object_view(victim).zone, g.object_view(victim).controller),
            (Zone::Battlefield, p.other())
        );
    }
}

#[test]
fn imprisonment_restricts_combat_and_exiles_the_bearer_to_make_blood() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Sigarda's Imprisonment", Zone::Hand);
    let cub = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut g, source, Some(Target::Card(cub)));
    settle(&mut g);
    let mut attack = g.clone();
    attack.state.step = Step::Attackers;
    attack.state.pending = Pending::Attackers;
    reject(&mut attack, Action::Attack { card: cub });
    let mut block = g.clone();
    block.state.active = p.other();
    begin_attack(&mut block, &[other]);
    assert!(!block.can_block_pair(cub, other));
    act(&mut g, activate(source, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(cub).zone, Zone::Exile);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    assert_eq!(tokens(&g, "Blood").len(), 1);
}

#[test]
fn supernatural_rescue_uses_conditional_flash_and_taps_up_to_two_opposing_creatures() {
    let p = Player::P1;
    let mut g = scenario(p.other());
    let source = put(&mut g, p, "Supernatural Rescue", Zone::Hand);
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    act(&mut g, Action::Pass);
    reject(&mut g, Action::AnnounceCast { card: source });
    put(&mut g, p, "Drogskol Infantry", Zone::Battlefield);
    cast(&mut g, source, Some(Target::Card(own)));
    choose_trigger_target(&mut g, Target::Card(foe));
    target_card(&mut g, other);
    settle(&mut g);
    assert!(g.object_view(foe).tapped && g.object_view(other).tapped);
    assert_eq!(stats(&g, own), (3, 4));
}

#[test]
fn nurturing_presence_gives_its_bearer_the_creature_entry_trigger() {
    let p = Player::P1;
    for recipient_controller in [p, p.other()] {
        let mut g = scenario(p);
        let host = put(
            &mut g,
            recipient_controller,
            "Hill Giant",
            Zone::Battlefield,
        );
        let aura = put(&mut g, p, "Nurturing Presence", Zone::Hand);
        g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
        act(&mut g, Action::AnnounceCast { card: aura });
        let target = Action::ChooseTarget {
            target: Target::Card(host),
        };
        let snapshot = g.snapshot();
        let mut indexed = g.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|a| a == &target)
            .unwrap();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut g, target.clone());
        assert_eq!(g.snapshot(), indexed.snapshot());
        g.restore(&snapshot).unwrap();
        act(&mut g, target);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(host)));
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        let spirits = tokens(&g, "Spirit");
        assert_eq!(spirits.len(), 1);
        let spirit = g.object_view(spirits[0]);
        assert_eq!(
            (spirit.controller, spirit.colors, stats(&g, spirits[0])),
            (p, 1, (1, 1))
        );
        assert!(spirit.keywords.contains(Keywords::FLYING));
        let after_entry = 3 + i128::from(recipient_controller == p);
        assert_eq!(stats(&g, host), (after_entry, after_entry));
        let kindred = put(&mut g, recipient_controller, "Firdoch Core", Zone::Hand);
        let opponent_creature = put(&mut g, recipient_controller.other(), "Bear Cub", Zone::Hand);
        let creature = put(&mut g, recipient_controller, "Hill Giant", Zone::Hand);
        let events = g.move_objects_raw(&[kindred, opponent_creature, creature], Zone::Battlefield);
        g.finish_zone_events(&events, &[]);
        assert_eq!(g.state.pending_triggers.len(), 1);
        let triggered = &g.state.pending_triggers[0];
        assert_eq!(triggered.controller, recipient_controller);
        assert_eq!(triggered.source.unwrap().object, g.object_ref(host));
        assert_eq!(triggered.entering_object, Some(g.object_ref(creature)));
        g.prepare_triggers();
        let mut blinked = g.clone();
        blinked.move_object(host, Zone::Exile);
        blinked.move_object(host, Zone::Battlefield);
        settle(&mut blinked);
        assert_eq!(stats(&blinked, host), (3, 3));
        g.move_object(aura, Zone::Hand);
        settle(&mut g);
        assert_eq!(stats(&g, host), (after_entry + 1, after_entry + 1));
        let next = put(&mut g, recipient_controller, "Hill Giant", Zone::Hand);
        g.move_object(next, Zone::Battlefield);
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(stats(&g, host), (after_entry + 1, after_entry + 1));
    }
}
