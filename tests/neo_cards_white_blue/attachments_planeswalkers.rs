use super::*;

fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn optional_done(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}
fn payment(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
fn ability(g: &mut Game, source: CardId, index: u16, target: Option<CardId>) {
    act(g, activate(source, index));
    if let Some(t) = target {
        target_card(g, t);
    }
    optional_done(g);
    payment(g);
}

#[test]
fn born_to_drive_counts_creatures_and_vehicles_once_and_channels_two_pilots() {
    let p = Player::P0;
    let mut g = scenario(p);
    let aura = put(&mut g, p, "Born to Drive", Zone::Hand);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let vehicle = put(&mut g, p, "Dragonfly Suit", Zone::Battlefield);
    let mut channel = g.clone();
    ability(&mut channel, aura, 0, None);
    settle(&mut channel);
    let pilots: Vec<_> = channel
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.is_token())
        .map(|(i, _)| i as CardId)
        .collect();
    assert_eq!(pilots.len(), 2);
    for id in pilots {
        assert!(channel.has_subtype(id, "Pilot"));
        assert_eq!(stats(&channel, id), (1, 1));
        assert!(
            channel
                .object_view(id)
                .keywords
                .contains(Keywords::CREW_VEHICLES_PLUS_TWO)
        );
    }
    cast(&mut g, aura, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (4, 4));
    g.move_object(vehicle, Zone::Hand);
    assert_eq!(stats(&g, bear), (3, 3));
}
#[test]
fn intercessors_arrest_stops_attacking_blocking_and_nonmana_activations() {
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Mothrider Patrol", Zone::Battlefield);
    let aura = put(&mut g, p, "Intercessor's Arrest", Zone::Hand);
    let other = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    cast(&mut g, aura, Some(Target::Card(host)));
    settle(&mut g);
    assert!(!g.can_declare_attacker(p, host));
    let mut defense = g.clone();
    defense.state.active = p.other();
    assert!(!defense.can_block_pair(host, other));
    reject(&mut g, activate(host, 0));
    g.move_object(aura, Zone::Hand);
    assert!(g.can_declare_attacker(p, host));
    defense.move_object(aura, Zone::Hand);
    assert!(defense.can_block_pair(host, other));
}
#[test]
fn touch_the_spirit_realm_has_distinct_battlefield_and_channel_return_deadlines() {
    let p = Player::P1;
    let mut root = scenario(p);
    let host = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let spirit = put(&mut root, p, "Touch the Spirit Realm", Zone::Hand);
    let mut g = root.clone();
    cast(&mut g, spirit, None);
    pair(&mut g);
    target_card(&mut g, host);
    optional_done(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(host).zone, Zone::Exile);
    let kill = put(&mut g, p, "Disenchant", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(spirit)));
    settle(&mut g);
    assert!(g.on_battlefield(host));
    ability(&mut root, spirit, 0, Some(host));
    settle(&mut root);
    assert_eq!(root.object_view(host).zone, Zone::Exile);
    assert_eq!(root.object_view(spirit).zone, Zone::Graveyard);
    root.begin_step(Step::End);
    root.prepare_triggers();
    settle(&mut root);
    assert!(root.on_battlefield(host));
    assert_eq!(root.object_view(host).controller, p.other());
}
#[test]
fn tamiyos_compleation_taps_removes_abilities_and_unattaches_an_enchanted_equipment() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let boots = put(&mut g, p.other(), "Swiftfoot Boots", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(boots), g.object_ref(bear)));
    let aura = put(&mut g, p, "Tamiyo's Compleation", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(boots)));
    settle(&mut g);
    assert!(g.object_view(boots).tapped);
    assert_eq!(g.object_view(boots).attached_to, None);
    assert!(!g.object_view(bear).keywords.contains(Keywords::HASTE));
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(boots)));
    g.state.active = p.other();
    g.begin_step(Step::Untap);
    assert!(g.object_view(boots).tapped);
}
#[test]
fn wandering_emperor_flashes_in_and_each_loyalty_ability_has_its_printed_result() {
    let p = Player::P1;
    for index in 0..3 {
        let mut g = scenario(p.other());
        let source = put(&mut g, p, "The Wandering Emperor", Zone::Hand);
        let target = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        g.state.objects[target as usize].tapped = true;
        act(&mut g, Action::Pass);
        cast(&mut g, source, None);
        settle(&mut g);
        if g.actor() != Some(p) {
            act(&mut g, Action::Pass);
        }
        assert_eq!(g.counter_count(source, CounterKind::Loyalty), 3);
        ability(&mut g, source, index, (index != 1).then_some(target));
        settle(&mut g);
        match index {
            0 => {
                assert_eq!(g.counter_count(target, CounterKind::PlusOne), 1);
                assert!(
                    g.object_view(target)
                        .keywords
                        .contains(Keywords::FIRST_STRIKE)
                );
            }
            1 => assert!(
                g.state
                    .objects
                    .iter()
                    .enumerate()
                    .any(|(i, o)| o.is_token() && g.has_subtype(i as CardId, "Samurai"))
            ),
            _ => {
                assert_eq!(g.object_view(target).zone, Zone::Exile);
                assert_eq!(g.state.players[p.index()].life, 22);
            }
        }
    }
}
#[test]
fn tezzerets_animation_distinguishes_vehicles_and_his_emblem_draws_on_artifact_taps() {
    let p = Player::P0;
    for (index, host, expected) in [
        (1, "Dragonfly Suit", (3, 2)),
        (1, "Swiftfoot Boots", (4, 4)),
        (2, "Island", (0, 0)),
    ] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Tezzeret, Betrayer of Flesh", Zone::Hand);
        cast(&mut g, source, None);
        settle(&mut g);
        assert_eq!(g.counter_count(source, CounterKind::Loyalty), 4);
        let item = put(&mut g, p, host, Zone::Battlefield);
        if index == 1 {
            ability(&mut g, source, 1, Some(item));
            settle(&mut g);
            assert!(g.is_creature(item));
            assert_eq!(stats(&g, item), expected);
        } else {
            g.set_counters(source, Counters::of(CounterKind::Loyalty, 6));
            ability(&mut g, source, 2, None);
            settle(&mut g);
            let rock = put(&mut g, p, "Candy Trail", Zone::Battlefield);
            g.tap_objects_as(p, &[rock]);
            g.prepare_triggers();
            settle(&mut g);
            assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
        }
    }
}
#[test]
fn reality_heist_discounts_by_controlled_artifacts_and_selects_at_most_two_from_seven() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Reality Heist", Zone::Hand);
    g.state.players[p.index()].mana = [0, 2, 0, 0, 0, 3];
    put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    reject(&mut g, Action::AnnounceCast { card: spell });
    put(&mut g, p, "Dragonfly Suit", Zone::Battlefield);
    let a = put(&mut g, p, "Swiftfoot Boots", Zone::Library);
    let b = put(&mut g, p, "Dragonfly Suit", Zone::Library);
    let miss = put(&mut g, p, "Island", Zone::Library);
    cast(&mut g, spell, None);
    pair(&mut g);
    assert!(g.observe(p.other()).library_selection.is_none());
    reject(&mut g, Action::SelectLibrary { card: miss });
    act(&mut g, Action::SelectLibrary { card: a });
    act(&mut g, Action::SelectLibrary { card: b });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    assert_eq!(g.object_view(a).zone, Zone::Hand);
    assert_eq!(g.object_view(b).zone, Zone::Hand);
}

#[test]
fn first_artifact_activation_spends_tezzerets_discount_even_before_the_second_equip() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Tezzeret, Betrayer of Flesh", Zone::Battlefield);
    let first = put(&mut g, p, "Ancestral Katana", Zone::Battlefield);
    let second = put(&mut g, p, "Ancestral Katana", Zone::Battlefield);
    let bearer = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    ability(&mut g, first, 0, Some(bearer));
    settle(&mut g);
    assert_eq!(g.object_view(first).attached_to, Some(g.object_ref(bearer)));
    assert_eq!(stats(&g, bearer), (4, 3));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    g.state.players[p.index()].mana[5] = 2;
    reject(&mut g, activate(second, 0));
    g.state.players[p.index()].mana[5] = 3;
    ability(&mut g, second, 0, Some(bearer));
    settle(&mut g);
    assert_eq!(stats(&g, bearer), (6, 4));
}

#[test]
fn tezzerets_plus_one_draws_two_and_can_discard_one_artifact_instead_of_two_cards() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Tezzeret, Betrayer of Flesh", Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    let artifact = put(&mut g, p, "Dragonfly Suit", Zone::Hand);
    let first = put(&mut g, p, "Forest", Zone::Library);
    let second = put(&mut g, p, "Island", Zone::Library);
    ability(&mut g, source, 0, None);
    pair(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    let mut normal = g.clone();
    act(&mut normal, Action::DeclineEffectPayment);
    act(&mut normal, Action::Discard { card: first });
    act(&mut normal, Action::Discard { card: second });
    assert_eq!(normal.object_view(artifact).zone, Zone::Hand);
    choose(&mut g, |a| {
        matches!(a,Action::Discard{card} if *card==artifact)
            || matches!(a,Action::ChooseEffectObject{object} if object.card==artifact)
    });
    settle(&mut g);
    assert_eq!(g.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(g.object_view(first).zone, Zone::Hand);
    assert_eq!(g.counter_count(source, CounterKind::Loyalty), 5);
}

#[test]
fn short_circuit_removes_flying_from_dragonfly_suit_only_while_it_is_a_creature() {
    let p = Player::P1;
    let mut g = scenario(p);
    let vehicle = put(&mut g, p, "Dragonfly Suit", Zone::Battlefield);
    let pilot = put(&mut g, p, "Hotshot Mechanic", Zone::Battlefield);
    let aura = put(&mut g, p.other(), "Short Circuit", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, aura, Some(Target::Card(vehicle)));
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(vehicle)));
    assert!(!g.is_creature(vehicle));
    assert!(g.object_view(vehicle).keywords.contains(Keywords::FLYING));
    if g.actor() != Some(p) {
        act(&mut g, Action::Pass);
    }
    act(&mut g, activate(vehicle, 0));
    payment(&mut g);
    let object = g.object_ref(pilot);
    act(&mut g, Action::ChooseCrewer { object });
    act(&mut g, Action::FinishCrew);
    settle(&mut g);
    assert!(g.is_creature(vehicle));
    assert_eq!(stats(&g, vehicle), (0, 2));
    assert!(!g.object_view(vehicle).keywords.contains(Keywords::FLYING));
    let mut removed = g.clone();
    removed.move_object(aura, Zone::Graveyard);
    assert_eq!(stats(&removed, vehicle), (3, 2));
    assert!(
        removed
            .object_view(vehicle)
            .keywords
            .contains(Keywords::FLYING)
    );
    g.finish_cleanup();
    assert!(!g.is_creature(vehicle));
    assert!(g.object_view(vehicle).keywords.contains(Keywords::FLYING));
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(vehicle)));
}
