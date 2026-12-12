use super::*;

#[test]
fn cemetery_creatures_use_the_exact_exiled_card_and_offer_the_reflexive_target_after_exiling() {
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p.other(), "Swamp", Zone::Graveyard);
    let gate = cast_named(&mut g, p, "Cemetery Gatekeeper", None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    let object = g.object_ref(land);
    act(&mut g, Action::SelectResolutionExile { object });
    settle(&mut g);
    assert!(g.keywords(gate).contains(Keywords::FIRST_STRIKE));
    let hand = put(&mut g, p, "Mountain", Zone::Hand);
    act(&mut g, Action::PlayLand { card: hand });
    let mut blink = g.clone();
    blink.move_object(land, Zone::Hand);
    blink.move_object(land, Zone::Exile);
    settle(&mut blink);
    assert_eq!(life_total(&blink, p), 20);
    settle(&mut g);
    assert_eq!(life_total(&g, p), 18);
    for entering in [false, true] {
        let mut g = scenario(p);
        let fuel = put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
        let target = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        g.add_counter(target, CounterKind::PlusOne, 2);
        g.add_counter(target, CounterKind::Shield, 1);
        let source = if entering {
            let id = cast_named(&mut g, p, "Cemetery Desecrator", None);
            pass_pair(&mut g);
            id
        } else {
            let id = put(&mut g, p, "Cemetery Desecrator", Zone::Battlefield);
            g.move_object(id, Zone::Graveyard);
            g.prepare_triggers();
            id
        };
        pass_pair(&mut g);
        let own = g.object_ref(source);
        reject(&mut g, Action::SelectResolutionExile { object: own });
        let object = g.object_ref(fuel);
        act(&mut g, Action::SelectResolutionExile { object });
        let mut counters = g.clone();
        act(&mut counters, Action::ChooseMode { mode: 0 });
        choose_target(&mut counters, Target::Card(target));
        pass_pair(&mut counters);
        act(
            &mut counters,
            Action::SelectTargetCounter {
                counter: CounterKind::Shield,
            },
        );
        act(
            &mut counters,
            Action::SelectTargetCounter {
                counter: CounterKind::PlusOne,
            },
        );
        act(&mut counters, Action::FinishTargetCounterRemoval);
        assert_eq!(counters.counter_count(target, CounterKind::Shield), 0);
        assert_eq!(counters.counter_count(target, CounterKind::PlusOne), 1);
        act(&mut g, Action::ChooseMode { mode: 1 });
        choose_target(&mut g, Target::Card(target));
        g.move_object(fuel, Zone::Hand);
        settle(&mut g);
        assert_eq!(stats(&g, target), (3, 3));
    }
}
#[test]
fn sorin_looks_privately_and_reveals_only_on_acceptance_creates_his_vampire_and_drains_thirteen() {
    let p = Player::P1;
    let mut g = scenario(p);
    let s = cast_named(&mut g, p, "Sorin the Mirthless", None);
    settle(&mut g);
    assert_eq!(g.counter_count(s, CounterKind::Loyalty), 4);
    let top = put(&mut g, p, "Hill Giant", Zone::Library);
    let mut vampire = g.clone();
    act(&mut vampire, activation(s, 1));
    pay(&mut vampire);
    settle(&mut vampire);
    let token = tokens(&vampire, p, Card::from_catalogue_id(7802))[0];
    assert_eq!(stats(&vampire, token), (2, 3));
    assert!(
        vampire
            .keywords(token)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    let mut ultimate = g.clone();
    ultimate.add_counter(s, CounterKind::Loyalty, 3);
    act(&mut ultimate, activation(s, 2));
    choose_target(&mut ultimate, Target::Player(p.other()));
    pay(&mut ultimate);
    settle(&mut ultimate);
    assert_eq!(
        (life_total(&ultimate, p), life_total(&ultimate, p.other())),
        (33, 7)
    );
    act(&mut g, activation(s, 0));
    pay(&mut g);
    pass_pair(&mut g);
    assert_eq!(
        g.observe(p).known_library_top[p.index()].unwrap().object,
        g.object_ref(top)
    );
    assert!(g.observe(p.other()).known_library_top[p.index()].is_none());
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(top).zone, Zone::Library);
    assert_eq!(life_total(&decline, p), 20);
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    assert_eq!(life_total(&g, p), 16);
}
#[test]
fn chandra_tracks_red_cards_and_red_spells_separately_and_her_emblem_remembers_actual_mana() {
    let p = Player::P0;
    let mut g = scenario(p);
    let c = cast_named(&mut g, p, "Chandra, Dressed to Kill", None);
    settle(&mut g);
    assert_eq!(g.counter_count(c, CounterKind::Loyalty), 3);
    let mut plus = g.clone();
    let red = plus.state.players[p.index()].mana[3];
    act(&mut plus, activation(c, 0));
    choose_target(&mut plus, Target::Player(p.other()));
    pay(&mut plus);
    settle(&mut plus);
    assert_eq!(plus.state.players[p.index()].mana[3], red + 1);
    assert_eq!(life_total(&plus, p.other()), 19);
    let back = put(&mut g, p, "Questing Druid // Seek the Beast", Zone::Library);
    let mut exile = g.clone();
    act(&mut exile, activation(c, 1));
    pay(&mut exile);
    settle(&mut exile);
    assert_eq!(exile.object_view(back).zone, Zone::Exile);
    reject(&mut exile, Action::AnnounceAdventure { card: back });
    let spell = put(&mut g, p, "Goblin Piker", Zone::Library);
    g.add_counter(c, CounterKind::Loyalty, 4);
    act(&mut g, activation(c, 2));
    pay(&mut g);
    settle(&mut g);
    assert!(
        g.legal_actions()
            .contains(&Action::AnnounceAdventure { card: back })
    );
    act(&mut g, Action::AnnounceExile { card: spell });
    pay(&mut g);
    choose_target(&mut g, Target::Player(p.other()));
    settle(&mut g);
    assert!(g.on_battlefield(spell));
    assert_eq!(life_total(&g, p.other()), 18);
}
#[test]
fn curse_of_hospitality_gives_only_the_creatures_controller_access_to_the_exact_exiled_card() {
    let p = Player::P1;
    let mut g = scenario(p);
    let curse = cast_named(
        &mut g,
        p,
        "Curse of Hospitality",
        Some(Target::Player(p.other())),
    );
    settle(&mut g);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let card = put(&mut g, p.other(), "Grizzly Bears", Zone::Library);
    assert!(!g.keywords(bear).contains(Keywords::TRAMPLE));
    declared_attack(&mut g, &[bear]);
    assert!(g.keywords(bear).contains(Keywords::TRAMPLE));
    damage(&mut g, bear, Target::Player(p.other()), 2, true);
    g.move_object(curse, Zone::Graveyard);
    g.move_object(bear, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    let permissions = g.observe(p).exile_permissions;
    assert_eq!(permissions.len(), 1);
    assert_eq!(permissions[0].player, p);
    assert_eq!(permissions[0].object, g.object_ref(card));
    assert!(permissions[0].spend_any_color && !permissions[0].cast_only);
    g.state.step = Step::Main2;
    g.state.players[p.index()].mana = [2, 0, 0, 0, 0, 0];
    act(&mut g, Action::AnnounceExile { card });
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(card));
}
