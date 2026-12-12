use super::*;

fn mana(color: usize, amount: u32) -> [u32; 6] {
    let mut result = [0; 6];
    result[color] = amount;
    result
}
fn channel(g: &mut Game, id: CardId, target: Option<CardId>) {
    act(g, activation(id, 1));
    if let Some(id) = target {
        choose_card(g, id);
    }
    finish_payment(g);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
}

#[test]
fn channel_lands_produce_their_color_and_never_discount_the_colored_symbol() {
    let p = Player::P0;
    for (name, color) in [
        ("Boseiju, Who Endures", 4),
        ("Eiganjo, Seat of the Empire", 0),
        ("Otawara, Soaring City", 1),
        ("Sokenzan, Crucible of Defiance", 3),
        ("Takenuma, Abandoned Mire", 2),
    ] {
        let mut g = scenario(p);
        let land = put(&mut g, p, name, Zone::Battlefield);
        g.state.players[p.index()].mana = [0; 6];
        let production = mana(color, 1);
        act(
            &mut g,
            Action::ActivateMana {
                card: land,
                ability: 0,
                payment: [0; 6],
                counter_payment: Counters::default(),
                production,
            },
        );
        assert_eq!(g.state.players[p.index()].mana, production);
        assert!(g.object_view(land).tapped);
    }
    let mut g = scenario(p);
    for name in [
        "Alesha, Who Laughs at Fate",
        "Satoru Umezawa",
        "Giada, Font of Hope",
    ] {
        put(&mut g, p, name, Zone::Battlefield);
    }
    let sokenzan = put(&mut g, p, "Sokenzan, Crucible of Defiance", Zone::Hand);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    reject(&mut g, activation(sokenzan, 1));
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    channel(&mut g, sokenzan, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    let spirits: Vec<_> = g
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.zone == Zone::Battlefield && o.card == Card::from_catalogue_id(7492))
        .map(|(i, _)| i as CardId)
        .collect();
    assert_eq!(spirits.len(), 2);
    for &s in &spirits {
        assert!(g.keywords(s).contains(Keywords::HASTE));
    }
    g.finish_cleanup();
    for s in spirits {
        assert!(!g.keywords(s).contains(Keywords::HASTE));
    }
}

#[test]
fn boseiju_targets_only_an_opponents_qualifying_permanent_and_searches_basic_land_types() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Boseiju, Who Endures", Zone::Hand);
    let own = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let basic = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let victim = put(&mut g, p.other(), "Uncharted Haven", Zone::Battlefield);
    let good = put(&mut g, p.other(), "Sunlit Marsh", Zone::Library);
    let plain = put(&mut g, p.other(), "Mech Hangar", Zone::Library);
    act(&mut g, activation(source, 1));
    for id in [basic, own] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    choose_card(&mut g, victim);
    finish_payment(&mut g);
    let mut protected = g.clone();
    protected.add_counter(victim, CounterKind::Shield, 1);
    pair(&mut protected);
    assert!(protected.on_battlefield(victim));
    assert_eq!(protected.counter_count(victim, CounterKind::Shield), 0);
    assert_eq!(protected.actor(), Some(p.other()));
    act(&mut protected, Action::ChooseOptional { accept: false });
    assert_eq!(protected.object_view(good).zone, Zone::Library);
    pair(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(g.actor(), Some(p.other()));
    act(&mut g, Action::ChooseOptional { accept: true });
    reject(&mut g, Action::ChooseSearch { card: plain });
    act(&mut g, Action::ChooseSearch { card: good });
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert!(g.on_battlefield(good));
    assert!(g.object_view(good).tapped);
}

#[test]
fn otawara_bounces_an_opposing_artifact_land_and_eiganjo_requires_combat() {
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let rock = put(&mut g, p.other(), "Scene of the Crime", Zone::Battlefield);
    let source = put(&mut g, p, "Otawara, Soaring City", Zone::Hand);
    act(&mut g, activation(source, 1));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    choose_card(&mut g, rock);
    finish_payment(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(rock).zone, Zone::Hand);
    assert_eq!(g.object_view(rock).owner, p.other());
    let eiganjo = put(&mut g, p, "Eiganjo, Seat of the Empire", Zone::Hand);
    let attack = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    reject(&mut g, activation(eiganjo, 1));
    g.begin_step(Step::BeginCombat);
    pair(&mut g);
    act(&mut g, Action::Attack { card: attack });
    act(&mut g, Action::FinishAttackers);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 2];
    channel(&mut g, eiganjo, Some(attack));
    settle(&mut g);
    assert_eq!(g.object_view(attack).zone, Zone::Graveyard);
}

#[test]
fn hangar_mana_is_restricted_and_its_animation_does_not_crew() {
    let p = Player::P0;
    let mut g = scenario(p);
    let hangar = put(&mut g, p, "Mech Hangar", Zone::Battlefield);
    let pilot = put(&mut g, p, "Hotshot Mechanic", Zone::Hand);
    let off = put(&mut g, p, "Savannah Lions", Zone::Hand);
    let v = put(&mut g, p.other(), "Brute Suit", Zone::Battlefield);
    g.state.players[p.index()].mana = [0; 6];
    act(
        &mut g,
        Action::ActivateMana {
            card: hangar,
            ability: 1,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [1, 0, 0, 0, 0, 0],
        },
    );
    reject(&mut g, Action::AnnounceCast { card: off });
    cast(&mut g, pilot, None);
    settle(&mut g);
    assert!(g.on_battlefield(pilot));
    g.state.objects[hangar as usize].tapped = false;
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    act(&mut g, activation(hangar, 2));
    choose_card(&mut g, v);
    finish_payment(&mut g);
    settle(&mut g);
    assert!(g.is_creature(v));
    assert_eq!(stats(&g, v), (4, 3));
    assert!(g.observe(p).crewed_vehicles.is_empty());
    g.finish_cleanup();
    assert!(!g.is_creature(v));
}

#[test]
fn roadside_draws_independently_and_takenuma_mills_before_mandatory_recovery() {
    let p = Player::P1;
    let mut g = scenario(p);
    let roadside = put(&mut g, p, "Roadside Reliquary", Zone::Battlefield);
    put(&mut g, p, "Bronze Cudgels", Zone::Battlefield);
    put(&mut g, p, "Doubling Season", Zone::Battlefield);
    act(&mut g, activation(roadside, 1));
    finish_payment(&mut g);
    let start = g.hand_count(p);
    settle(&mut g);
    assert_eq!(g.hand_count(p), start + 2);
    assert_eq!(g.object_view(roadside).zone, Zone::Graveyard);
    let takenuma = put(&mut g, p, "Takenuma, Abandoned Mire", Zone::Hand);
    let guy = put(&mut g, p, "Hill Giant", Zone::Library);
    channel(&mut g, takenuma, None);
    pair(&mut g);
    assert_eq!(g.object_view(guy).zone, Zone::Graveyard);
    assert!(
        !g.legal_actions()
            .contains(&Action::ChooseOptional { accept: false })
    );
    let object = g.object_ref(guy);
    act(&mut g, Action::SelectGraveyardReturn { object });
    settle(&mut g);
    assert_eq!(g.object_view(guy).zone, Zone::Hand);
}
