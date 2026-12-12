use super::*;

#[test]
fn squire_farmer_and_recluse_transform_from_their_own_events_and_graveyard() {
    let p = Player::P1;
    let mut g = scenario(p);
    let farmer = put(&mut g, p, "Desperate Farmer", Zone::Battlefield);
    let recluse = put(&mut g, p, "Ragged Recluse", Zone::Battlefield);
    let squire = put(&mut g, p, "Bloodsworn Squire", Zone::Battlefield);
    let victim = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    assert!(g.keywords(farmer).contains(Keywords::LIFELINK));
    g.move_object(victim, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(farmer).name, "Depraved Harvester");
    assert!(g.keywords(farmer).contains(Keywords::LIFELINK));
    put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let discard = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    act(&mut g, activation(squire, 0));
    pay_with(&mut g, &[discard]);
    settle(&mut g);
    assert!(g.object_view(squire).tapped && g.keywords(squire).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(g.object_view(squire).name, "Bloodsworn Squire");
    let fourth = put(&mut g, p, "Hill Giant", Zone::Hand);
    act(&mut g, activation(squire, 0));
    pay_with(&mut g, &[fourth]);
    settle(&mut g);
    assert_eq!(g.object_view(squire).name, "Bloodsworn Knight");
    assert_eq!(stats(&g, squire), (4, 4));
    let fifth = put(&mut g, p, "Hill Giant", Zone::Hand);
    act(&mut g, activation(squire, 0));
    pay_with(&mut g, &[fifth]);
    settle(&mut g);
    assert_eq!(stats(&g, squire), (5, 5));
    step(&mut g, Step::End);
    settle(&mut g);
    assert_eq!(g.object_view(recluse).name, "Odious Witch");
    declared_attack(&mut g, &[recluse]);
    settle(&mut g);
    assert_eq!((life_total(&g, p), life_total(&g, p.other())), (21, 19));
}

#[test]
fn fodder_traveler_and_henrika_transform_after_live_combat_or_upkeep_choices() {
    let p = Player::P0;
    let mut g = scenario(p);
    let fodder = put(&mut g, p, "Catapult Fodder", Zone::Battlefield);
    let wall = cast_named(&mut g, p, "Unhallowed Phalanx", None);
    settle(&mut g);
    assert!(g.object_view(wall).tapped);
    step(&mut g, Step::BeginCombat);
    assert!(g.state.stack.is_empty());
    put(&mut g, p, "Gluttonous Guest", Zone::Battlefield);
    step(&mut g, Step::BeginCombat);
    settle(&mut g);
    assert_eq!(g.object_view(fodder).name, "Catapult Captain");
    act(&mut g, activation(fodder, 0));
    choose_target(&mut g, Target::Player(p.other()));
    pay_with(&mut g, &[wall]);
    settle(&mut g);
    assert!(g.object_view(fodder).tapped);
    assert_eq!(life_total(&g, p.other()), 7);
    let traveler = put(&mut g, p, "Innocent Traveler", Zone::Battlefield);
    let human = put(
        &mut g,
        p.other(),
        "Resolute Reinforcements",
        Zone::Battlefield,
    );
    step(&mut g, Step::Upkeep);
    pass_pair(&mut g);
    let mut paid = g.clone();
    let object = paid.object_ref(human);
    act(&mut paid, Action::Sacrifice { object });
    settle(&mut paid);
    assert_eq!(paid.object_view(traveler).name, "Innocent Traveler");
    act(&mut g, Action::DeclineEffectPayment);
    settle(&mut g);
    assert_eq!(g.object_view(traveler).name, "Malicious Invader");
    assert_eq!(stats(&g, traveler), (5, 3));
    g.move_object(human, Zone::Hand);
    assert_eq!(stats(&g, traveler), (3, 3));
    let henrika = put(&mut g, p, "Henrika Domnathi", Zone::Battlefield);
    let before = g.hand_count(p);
    step(&mut g, Step::BeginCombat);
    act(&mut g, Action::ChooseMode { mode: 1 });
    settle(&mut g);
    assert_eq!(g.hand_count(p), before + 1);
    assert_eq!(life_total(&g, p), 19);
    step(&mut g, Step::BeginCombat);
    reject(&mut g, Action::ChooseMode { mode: 1 });
    act(&mut g, Action::ChooseMode { mode: 2 });
    settle(&mut g);
    assert_eq!(g.object_view(henrika).name, "Henrika, Infernal Seer");
    assert!(
        g.keywords(henrika).contains(
            Keywords::FLYING
                .union(Keywords::DEATHTOUCH)
                .union(Keywords::LIFELINK)
        )
    );
    act(&mut g, activation(henrika, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, henrika), (4, 4));
    assert_eq!(stats(&g, traveler), (4, 3));
    assert_eq!(stats(&g, fodder), (2, 6));
}

#[test]
fn curtains_reveals_discard_options_and_restless_bloodseeker_consumes_exactly_two_blood() {
    let p = Player::P1;
    let mut g = scenario(p);
    let curtains = put(&mut g, p, "Concealing Curtains", Zone::Battlefield);
    let creature = put(&mut g, p.other(), "Hill Giant", Zone::Hand);
    let land = put(&mut g, p.other(), "Forest", Zone::Hand);
    assert!(g.keywords(curtains).contains(Keywords::DEFENDER));
    let mut late = g.clone();
    late.state.step = Step::Upkeep;
    reject(&mut late, activation(curtains, 0));
    act(&mut g, activation(curtains, 0));
    pay(&mut g);
    pass_pair(&mut g);
    choose_target(&mut g, Target::Player(p.other()));
    pass_pair(&mut g);
    assert!(g.keywords(curtains).contains(Keywords::MENACE));
    let land = g.object_ref(land);
    reject(&mut g, Action::ChooseHandCard { object: Some(land) });
    let object = g.object_ref(creature);
    let hand = g.hand_count(p.other());
    act(
        &mut g,
        Action::ChooseHandCard {
            object: Some(object),
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(g.hand_count(p.other()), hand);
    let seeker = put(&mut g, p, "Restless Bloodseeker", Zone::Battlefield);
    step(&mut g, Step::End);
    assert!(g.state.stack.is_empty());
    g.gain_life(p, 1);
    step(&mut g, Step::End);
    settle(&mut g);
    assert_eq!(tokens(&g, p, BLOOD).len(), 1);
    g.state.step = Step::Main2;
    reject(&mut g, activation(seeker, 0));
    spawn(&mut g, p, BLOOD, Zone::Battlefield);
    let blood = tokens(&g, p, BLOOD);
    act(&mut g, activation(seeker, 0));
    pay_with(&mut g, &blood);
    settle(&mut g);
    assert_eq!(g.object_view(seeker).name, "Bloodsoaked Reveler");
    assert!(tokens(&g, p, BLOOD).is_empty());
    act(&mut g, activation(seeker, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!((life_total(&g, p), life_total(&g, p.other())), (23, 18));
    step(&mut g, Step::End);
    settle(&mut g);
    assert_eq!(tokens(&g, p, BLOOD).len(), 1);
}

#[test]
fn suitor_and_puppeteer_follow_only_the_two_attackers_and_dancer_retains_red() {
    let p = Player::P0;
    let mut g = scenario(p);
    let suitor = put(&mut g, p, "Alluring Suitor", Zone::Battlefield);
    let puppet = put(&mut g, p, "Creepy Puppeteer", Zone::Battlefield);
    let other = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let mut solo = g.clone();
    declared_attack(&mut solo, &[puppet]);
    assert!(solo.state.stack.is_empty());
    let before = g.state.players[p.index()].mana[3];
    declared_attack(&mut g, &[puppet, other]);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    for _ in 0..12 {
        if g.state.stack.is_empty() && g.state.pending == Pending::Priority {
            break;
        }
        if g.legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
        {
            act(&mut g, Action::ChooseOptional { accept: true });
        } else {
            act(&mut g, Action::Pass);
        }
    }
    assert_eq!(g.object_view(suitor).name, "Deadly Dancer");
    assert_eq!(stats(&g, other), (4, 3));
    assert_eq!(g.state.players[p.index()].mana[3], before + 2);
    assert!(g.keywords(suitor).contains(Keywords::TRAMPLE));
    act(&mut g, activation(suitor, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(suitor),
        },
    );
    choose_target(&mut g, Target::Card(other));
    pay(&mut g);
    while matches!(g.state.pending, Pending::ManaLotSpend { .. }) {
        choose(&mut g, |a| matches!(a, Action::ChooseManaLotSpend { .. }));
    }
    settle(&mut g);
    assert_eq!(stats(&g, suitor), (4, 3));
    assert_eq!(stats(&g, other), (5, 3));
}

#[test]
fn visionary_and_berserker_track_the_exact_played_card_and_sorcery_activation() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Voltaic Visionary", Zone::Battlefield);
    let second = put(&mut g, p, "Voltaic Visionary", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Library);
    let mut late = g.clone();
    late.state.step = Step::Upkeep;
    reject(&mut late, activation(source, 0));
    act(&mut g, activation(source, 0));
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(source).tapped);
    assert_eq!(life_total(&g, p), 18);
    assert_eq!(g.object_view(land).zone, Zone::Exile);
    let mut blinked = g.clone();
    blinked.move_object(source, Zone::Hand);
    blinked.move_object(source, Zone::Battlefield);
    act(&mut blinked, Action::PlayLand { card: land });
    settle(&mut blinked);
    assert_eq!(blinked.object_view(source).name, "Voltaic Visionary");
    act(&mut g, Action::PlayLand { card: land });
    settle(&mut g);
    assert_eq!(g.object_view(source).name, "Volt-Charged Berserker");
    assert!(g.keywords(source).contains(Keywords::CANT_BLOCK));
    assert_eq!(g.object_view(second).name, "Voltaic Visionary");
}
