use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn enter(g: &mut Game, p: Player, name: &str) -> CardId {
    let id = put(g, p, name, Zone::Hand);
    g.move_object(id, Zone::Battlefield);
    g.prepare_triggers();
    id
}
fn target(g: &mut Game, t: Target) {
    act(g, Action::ChooseTarget { target: t });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}
fn selected(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    act(g, Action::ChooseEffectObject { object });
}
fn sacrifice(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    act(g, Action::Sacrifice { object });
}
fn activate(g: &mut Game, id: CardId, ability: u16, t: Option<Target>) {
    let a = Action::AnnounceActivate {
        card: id,
        ability,
        counter_payment: Counters::default(),
    };
    if g.legal_actions().contains(&a) {
        act(g, a);
        if let Some(v) = t {
            target(g, v);
        }
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(g);
        }
    } else {
        choose(
            g,
            |a| matches!(a,Action::Activate{card,ability:slot,target,..} if *card==id&&*slot==ability&&*target==t),
        );
    }
}
fn order(g: &mut Game) {
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(g, |a| matches!(a, Action::PutTrigger { .. }));
    }
}
fn reach_attackers(g: &mut Game) {
    for _ in 0..4 {
        if g.state.pending == Pending::Attackers {
            return;
        }
        act(g, Action::Pass);
    }
    assert_eq!(g.state.pending, Pending::Attackers);
}

#[test]
fn fauna_filters_the_discard_and_reveals_the_library_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Fauna Shaman", Zone::Battlefield);
    let legal = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let illegal = put(&mut g, p, "Forest", Zone::Hand);
    let find = put(&mut g, p, "Hill Giant", Zone::Library);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let wrong = g.object_ref(illegal);
    reject(&mut g, Action::ChooseAdditionalCost { object: wrong });
    let object = g.object_ref(legal);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert!(g.object_view(source).tapped);
    assert_eq!(g.object_view(legal).zone, Zone::Graveyard);
    passes(&mut g);
    act(&mut g, Action::ChooseSearch { card: find });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_eq!(g.object_view(find).zone, Zone::Hand);
}

#[test]
fn titania_monitors_her_graveyard_and_melds_only_the_owned_pair() {
    let p = Player::P0;
    let mut g = scenario(p);
    let titania = put(&mut g, p, "Titania, Voice of Gaea", Zone::Battlefield);
    let land = put(&mut g, p, "Argoth, Sanctum of Nature", Zone::Battlefield);
    assert!(g.object_view(titania).keywords.contains(Keywords::REACH));
    let first = put(&mut g, p, "Forest", Zone::Battlefield);
    g.move_object(first, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    for _ in 0..3 {
        put(&mut g, p, "Forest", Zone::Graveyard);
    }
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    let mut lost = g.clone();
    lost.move_object(land, Zone::Exile);
    settle(&mut lost);
    assert!(lost.observe(p).melded_permanents.is_empty());
    passes(&mut g);
    if g.legal_actions()
        .iter()
        .any(|a| matches!(a, Action::ChooseEffectObject { .. }))
    {
        selected(&mut g, land);
    }
    assert_eq!(
        g.object_view(titania).card,
        Card::from_name("Titania, Gaea Incarnate").unwrap()
    );
    assert_eq!(g.observe(p).melded_permanents.len(), 1);
}

#[test]
fn titanias_command_orders_distinct_modes_and_samples_the_graveyard() {
    let p = Player::P0;
    for mode in 0..6 {
        let mut g = scenario(p);
        let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let dead = put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
        let land = put(&mut g, p, "Island", Zone::Library);
        let second = put(&mut g, p, "Forest", Zone::Library);
        let spell = put(&mut g, p, "Titania's Command", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, Action::ChooseMode { mode });
        if mode < 3 {
            target(&mut g, Target::Player(p.other()));
        }
        pay(&mut g);
        passes(&mut g);
        if [0, 3, 4].contains(&mode) {
            for id in [land, second] {
                act(&mut g, Action::ChooseSearch { card: id });
            }
            if g.legal_actions().contains(&Action::FinishSearch) {
                act(&mut g, Action::FinishSearch);
            }
            assert!(g.object_view(land).tapped && g.object_view(second).tapped);
        }
        settle(&mut g);
        let boost = [2, 4, 5].contains(&mode);
        assert_eq!(
            g.object_view(bear).counters.plus_one,
            if boost { 2 } else { 0 }
        );
        if mode < 3 {
            assert_eq!(g.object_view(dead).zone, Zone::Exile);
            assert_eq!(g.state.players[p.index()].life, 21);
        }
        let tokens: Vec<_> = g
            .observe(p)
            .objects
            .into_iter()
            .filter(|o| o.is_token() && o.has_subtype("Bear") && o.zone == Zone::Battlefield)
            .collect();
        assert_eq!(tokens.len(), if [1, 3, 5].contains(&mode) { 2 } else { 0 });
        for o in tokens {
            assert_eq!(stats(&g, o.id), if boost { (4, 4) } else { (2, 2) });
        }
    }
}

#[test]
fn engineers_and_mightstone_apply_each_selected_mode() {
    let p = Player::P0;
    for (name, n) in [
        ("Arbalest Engineers", 3),
        ("The Mightstone and Weakstone", 2),
    ] {
        for mode in 0..n {
            let mut g = scenario(p);
            let target_creature = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
            let id = enter(&mut g, p, name);
            act(&mut g, Action::ChooseMode { mode });
            match (name, mode) {
                ("Arbalest Engineers", 0) => target(&mut g, Target::Player(p.other())),
                (_, 1) => target(&mut g, Target::Card(target_creature)),
                _ => {}
            }
            settle(&mut g);
            match (name, mode) {
                ("Arbalest Engineers", 0) => {
                    assert_eq!(g.state.players[p.other().index()].life, 19)
                }
                ("Arbalest Engineers", 1) => {
                    assert_eq!(g.object_view(target_creature).counters.plus_one, 1);
                    assert!(
                        g.object_view(target_creature)
                            .keywords
                            .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
                    );
                }
                ("Arbalest Engineers", _) => assert!(
                    g.observe(p)
                        .objects
                        .iter()
                        .any(|o| o.card == Card::from_catalogue_id(6972) && o.tapped)
                ),
                (_, 0) => assert_eq!(g.hand_count(p), 2),
                _ => assert_eq!(g.object_view(target_creature).zone, Zone::Graveyard),
            }
            if name.starts_with("The") {
                act(
                    &mut g,
                    Action::ActivateMana {
                        card: id,
                        ability: 0,
                        payment: [0; 6],
                        production: [0, 0, 0, 0, 0, 2],
                        counter_payment: Counters::default(),
                    },
                );
                assert!(g.object_view(id).tapped);
            }
        }
    }
}

#[test]
fn evangel_loots_and_modifies_itself_after_the_second_draw() {
    let p = Player::P0;
    let mut g = scenario(p);
    let discard = put(&mut g, p, "Island", Zone::Hand);
    let id = enter(&mut g, p, "Evangel of Synthesis");
    passes(&mut g);
    act(&mut g, Action::Discard { card: discard });
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
    assert_eq!(stats(&g, id), (2, 3));
    let opt = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, opt, None);
    settle(&mut g);
    assert_eq!(stats(&g, id), (3, 3));
    assert!(g.object_view(id).keywords.contains(Keywords::MENACE));
}

#[test]
fn junkyard_genius_spends_another_permanent_and_pumps_only_others() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let id = enter(&mut g, p, "Junkyard Genius");
    settle(&mut g);
    let artifact = g
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.card == Card::from_catalogue_id(6972))
        .unwrap();
    assert!(artifact.tapped);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: id,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let wrong = g.object_ref(id);
    reject(&mut g, Action::ChooseAdditionalCost { object: wrong });
    let object = g.object_ref(artifact.id);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, bear), (3, 2));
    assert!(
        g.object_view(bear)
            .keywords
            .contains(Keywords::MENACE.union(Keywords::HASTE))
    );
    assert!(!g.object_view(id).keywords.contains(Keywords::MENACE));
}

#[test]
fn mishra_drains_for_the_attack_and_melds_while_attacking() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mishra = put(&mut g, p, "Mishra, Claimed by Gix", Zone::Battlefield);
    let partner = put(&mut g, p, "Phyrexian Dragon Engine", Zone::Battlefield);
    reach_attackers(&mut g);
    act(&mut g, Action::Attack { card: mishra });
    let mut single = g.clone();
    act(&mut single, Action::FinishAttackers);
    settle(&mut single);
    assert_eq!(single.state.players[p.index()].life, 21);
    assert_eq!(single.state.players[p.other().index()].life, 19);
    assert_eq!(
        single.object_view(mishra).card,
        Card::from_name("Mishra, Claimed by Gix").unwrap()
    );
    act(&mut g, Action::Attack { card: partner });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    if g.legal_actions()
        .iter()
        .any(|a| matches!(a, Action::ChooseEffectObject { .. }))
    {
        selected(&mut g, partner);
    }
    if g.legal_actions()
        .iter()
        .any(|a| matches!(a, Action::ChooseEntryAttackingDefender { .. }))
    {
        act(
            &mut g,
            Action::ChooseEntryAttackingDefender {
                defender: CombatDefender::Player(p.other()),
            },
        );
    }
    assert_eq!(
        g.object_view(mishra).card,
        Card::from_name("Mishra, Lost to Phyrexia").unwrap()
    );
    assert!(g.object_view(mishra).attacking && g.object_view(mishra).tapped);
    assert_eq!(g.state.players[p.index()].life, 22);
}

#[test]
fn mishra_and_tocasia_grant_zone_and_recipient_specific_abilities() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mishra = put(&mut g, p, "Mishra, Tamer of Mak Fawa", Zone::Battlefield);
    let artifact = put(&mut g, p, "Goldvein Pick", Zone::Graveyard);
    let grant = Action::AnnounceGraveyardGrant {
        source: g.object_ref(artifact),
        grantor: g.object_ref(mishra),
        ability: 0,
    };
    act(&mut g, grant);
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(artifact).exile_on_exit);
    let mut ward = g.clone();
    let land = put(&mut ward, p.other(), "Forest", Zone::Battlefield);
    act(&mut ward, Action::Pass);
    let spell = put(&mut ward, p.other(), "Abrade", Zone::Hand);
    act(&mut ward, Action::AnnounceCast { card: spell });
    act(&mut ward, Action::ChooseMode { mode: 1 });
    target(&mut ward, Target::Card(artifact));
    pay(&mut ward);
    assert_eq!(ward.state.stack.len(), 2);
    passes(&mut ward);
    sacrifice(&mut ward, land);
    settle(&mut ward);
    assert_eq!(ward.object_view(land).zone, Zone::Graveyard);
    assert_eq!(ward.object_view(artifact).zone, Zone::Exile);
    let tocasia = put(&mut g, p, "Tocasia, Dig Site Mentor", Zone::Battlefield);
    let creature = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    assert!(
        g.object_view(creature)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    let a = Action::AnnounceCreatureGrant {
        source: g.object_ref(creature),
        grantor: g.object_ref(tocasia),
        ability: 0,
    };
    act(&mut g, a);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    passes(&mut g);
    assert!(g.observe(p.other()).library_choice.is_none());
    choose(&mut g, |a| {
        matches!(
            a,
            Action::ArrangeLibrary {
                destination: LibraryDestination::Graveyard,
                ..
            }
        )
    });
    assert!(g.object_view(creature).tapped);
    g.move_object(tocasia, Zone::Graveyard);
    let dead = put(&mut g, p, "Goldvein Pick", Zone::Graveyard);
    let other = put(&mut g, p, "Slagstone Refinery", Zone::Graveyard);
    let too_large = put(&mut g, p, "Portal to Phyrexia", Zone::Graveyard);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: tocasia,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(dead),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(too_large),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    act(&mut g, Action::FinishTargets);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(tocasia).zone, Zone::Exile);
    assert_eq!(g.object_view(dead).zone, Zone::Battlefield);
    assert_eq!(g.object_view(other).zone, Zone::Battlefield);
}

#[test]
fn saheeli_pays_with_an_untapped_artifact_and_creates_independent_effects() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = enter(&mut g, p, "Saheeli, Filigree Master");
    let artifact = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
    assert_eq!(g.object_view(source).counters.loyalty, 3);
    let mut thopters = g.clone();
    activate(&mut thopters, source, 1, None);
    settle(&mut thopters);
    let created: Vec<_> = thopters
        .observe(p)
        .objects
        .into_iter()
        .filter(|o| o.is_token() && o.has_subtype("Thopter"))
        .collect();
    assert_eq!(created.len(), 2);
    for o in &created {
        assert!(o.keywords.contains(Keywords::HASTE.union(Keywords::FLYING)));
        assert_eq!((o.power, o.toughness), (1, 1));
    }
    thopters.finish_cleanup();
    for o in created {
        assert!(
            !thopters
                .object_view(o.id)
                .keywords
                .contains(Keywords::HASTE)
        );
    }
    let mut emblem = g.clone();
    emblem.add_counter(source, CounterKind::Loyalty, 1);
    activate(&mut emblem, source, 2, None);
    settle(&mut emblem);
    assert!(
        emblem
            .observe(p)
            .objects
            .iter()
            .any(|o| o.card == Card::from_catalogue_id(6975) && o.zone == Zone::Command)
    );
    let artifact_creature = put(&mut emblem, p, "Mine Worker", Zone::Battlefield);
    assert_eq!(stats(&emblem, artifact_creature), (3, 2));
    let discounted = put(&mut emblem, p, "Goldvein Pick", Zone::Hand);
    act(
        &mut emblem,
        Action::Cast {
            card: discounted,
            target: None,
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    settle(&mut emblem);
    assert_eq!(emblem.object_view(discounted).zone, Zone::Battlefield);
    activate(&mut g, source, 0, None);
    passes(&mut g);
    assert!(g.observe(p.other()).library_choice.is_none());
    choose(&mut g, |a| {
        matches!(
            a,
            Action::ArrangeLibrary {
                destination: LibraryDestination::Top,
                ..
            }
        )
    });
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert_eq!(decline.hand_count(p), 0);
    assert!(!decline.object_view(artifact).tapped);
    let object = g.object_ref(artifact);
    act(&mut g, Action::ChooseAdditionalCost { object });
    act(&mut g, Action::PayResolutionMana { payment: [0; 6] });
    assert_eq!(g.hand_count(p), 1);
    assert!(g.object_view(artifact).tapped);
}

#[test]
fn skyfisher_uses_a_reflexive_target_and_optional_life_gain_cost() {
    let p = Player::P0;
    let mut g = scenario(p);
    let food = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let target_id = put(&mut g, p.other(), "Goldvein Pick", Zone::Battlefield);
    let spider = enter(&mut g, p, "Skyfisher Spider");
    passes(&mut g);
    let self_ref = g.object_ref(spider);
    reject(&mut g, Action::Sacrifice { object: self_ref });
    sacrifice(&mut g, food);
    target(&mut g, Target::Card(target_id));
    assert_eq!(g.object_view(target_id).zone, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.object_view(target_id).zone, Zone::Graveyard);
    g.move_object(spider, Zone::Graveyard);
    g.prepare_triggers();
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(spider).zone, Zone::Graveyard);
    assert_eq!(decline.state.players[p.index()].life, 20);
    act(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.state.players[p.index()].life, 22);
    assert_eq!(g.object_view(spider).zone, Zone::Exile);
}

#[test]
fn urzas_sorcery_activation_resolves_conditionally_and_its_back_has_two_loyalty_uses() {
    let p = Player::P0;
    let mut g = scenario(p);
    let u = put(&mut g, p, "Urza, Lord Protector", Zone::Battlefield);
    let discount = put(&mut g, p, "Divination", Zone::Hand);
    let mut front = g.clone();
    act(
        &mut front,
        Action::Cast {
            card: discount,
            target: None,
            payment: [0, 1, 0, 0, 0, 1],
        },
    );
    settle(&mut front);
    assert_eq!(front.hand_count(p), 2);
    activate(&mut g, u, 0, None);
    let mut missing = g.clone();
    settle(&mut missing);
    assert_eq!(
        missing.object_view(u).card,
        Card::from_name("Urza, Lord Protector").unwrap()
    );
    let stone = put(&mut g, p, "The Mightstone and Weakstone", Zone::Battlefield);
    passes(&mut g);
    selected(&mut g, stone);
    settle(&mut g);
    assert_eq!(
        g.object_view(u).card,
        Card::from_name("Urza, Planeswalker").unwrap()
    );
    assert_eq!(g.object_view(u).counters.loyalty, 7);
    let mut draw = g.clone();
    activate(&mut draw, u, 1, None);
    passes(&mut draw);
    choose(&mut draw, |a| matches!(a, Action::Discard { .. }));
    assert_eq!(draw.hand_count(p), 2);
    let mut exile = g.clone();
    let foe = put(&mut exile, p.other(), "Goldvein Pick", Zone::Battlefield);
    activate(&mut exile, u, 3, Some(Target::Card(foe)));
    settle(&mut exile);
    assert_eq!(exile.object_view(foe).zone, Zone::Exile);
    let mut wipe = g.clone();
    let own = put(&mut wipe, p, "Goldvein Pick", Zone::Battlefield);
    let foe = put(&mut wipe, p.other(), "Goldvein Pick", Zone::Battlefield);
    let bear = put(&mut wipe, p, "Grizzly Bears", Zone::Battlefield);
    wipe.add_counter(u, CounterKind::Loyalty, 4);
    activate(&mut wipe, u, 4, None);
    settle(&mut wipe);
    assert!(
        wipe.object_view(own)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    assert_eq!(wipe.object_view(own).zone, Zone::Battlefield);
    assert_eq!(wipe.object_view(u).zone, Zone::Battlefield);
    for card in [foe, bear] {
        assert_eq!(wipe.object_view(card).zone, Zone::Graveyard);
    }
    activate(&mut g, u, 0, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    act(
        &mut g,
        Action::Cast {
            card: discount,
            target: None,
            payment: [0, 1, 0, 0, 0, 0],
        },
    );
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
    activate(&mut g, u, 2, None);
    settle(&mut g);
    assert_eq!(
        g.observe(p)
            .objects
            .iter()
            .filter(|o| o.is_token() && o.has_subtype("Soldier"))
            .count(),
        2
    );
    let third = Action::AnnounceActivate {
        card: u,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut g, third);
}

#[test]
fn bladecoil_has_three_independent_colored_pair_triggers() {
    let p = Player::P0;
    for (value, payment, pairs) in [(0, [0, 2, 2, 2, 0, 0], 1usize), (6, [0, 4, 4, 4, 0, 0], 2)] {
        let mut g = scenario(p);
        let card = put(&mut g, p, "Bladecoil Serpent", Zone::Hand);
        let discarded: Vec<_> = (0..pairs)
            .map(|_| put(&mut g, p.other(), "Island", Zone::Hand))
            .collect();
        act(&mut g, Action::AnnounceCast { card });
        reject(&mut g, Action::PayCosts { payment });
        act(&mut g, Action::ChooseX { value });
        act(&mut g, Action::PayCosts { payment });
        assert_eq!(g.state.stack[0].mana_value(), 6 + u64::from(value));
        passes(&mut g);
        order(&mut g);
        assert_eq!(g.state.stack.len(), 3);
        for _ in 0..12 {
            if let Some(action) = g
                .legal_actions()
                .into_iter()
                .find(|a| matches!(a,Action::Discard{card} if discarded.contains(card)))
            {
                act(&mut g, action);
            } else if g.state.stack.is_empty() {
                break;
            } else {
                act(&mut g, Action::Pass);
            }
        }
        for id in discarded {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        assert_eq!(g.hand_count(p), pairs);
        assert_eq!(stats(&g, card), (5 + pairs as i128, 4));
        assert!(
            g.object_view(card)
                .keywords
                .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
        );
        g.finish_cleanup();
        assert_eq!(stats(&g, card), (5, 4));
        assert!(!g.object_view(card).keywords.contains(Keywords::HASTE));
    }
}

#[test]
fn wings_and_power_suit_follow_the_equipped_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let wings = put(&mut g, p, "Aeronaut's Wings", Zone::Battlefield);
    let suit = put(&mut g, p, "Thran Power Suit", Zone::Battlefield);
    for card in [wings, suit] {
        activate(&mut g, card, 0, Some(Target::Card(bear)));
        settle(&mut g);
    }
    assert_eq!(stats(&g, bear), (5, 4));
    assert!(g.object_view(bear).keywords.contains(Keywords::FLYING));
    activate(&mut g, wings, 0, Some(Target::Card(other)));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (3, 3));
    assert!(!g.object_view(bear).keywords.contains(Keywords::FLYING));
    assert!(g.object_view(other).keywords.contains(Keywords::FLYING));
    act(&mut g, Action::Pass);
    let shock = put(&mut g, p.other(), "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(bear)));
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    act(&mut g, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(g.object_view(bear).damage, 0);
}

#[test]
fn statue_retains_counters_when_animation_expires_and_liberator_checks_payment() {
    let p = Player::P0;
    let mut g = scenario(p);
    let statue = put(&mut g, p, "Levitating Statue", Zone::Battlefield);
    let liberator = put(
        &mut g,
        p,
        "Liberator, Urza's Battlethopter",
        Zone::Battlefield,
    );
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, spell, None);
    order(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(liberator).counters.plus_one, 1);
    assert_eq!(g.object_view(statue).counters.plus_one, 1);
    activate(&mut g, statue, 0, None);
    settle(&mut g);
    assert!(g.object_view(statue).has_subtype("Construct"));
    assert_eq!(stats(&g, statue), (2, 2));
    assert!(g.object_view(statue).keywords.contains(Keywords::FLYING));
    let mut flash = g.clone();
    flash.state.active = p.other();
    flash.state.priority = p;
    let pick = put(&mut flash, p, "Goldvein Pick", Zone::Hand);
    cast(&mut flash, pick, None);
    settle(&mut flash);
    assert_eq!(flash.object_view(pick).zone, Zone::Battlefield);
    assert_eq!(flash.object_view(liberator).counters.plus_one, 1);
    g.finish_cleanup();
    assert!(!g.object_view(statue).is_creature());
    assert_eq!(g.object_view(statue).counters.plus_one, 1);
}

#[test]
fn portal_sacrifices_opposing_creatures_and_reanimates_with_phyrexian_type() {
    let p = Player::P0;
    let mut g = scenario(p);
    let theirs: Vec<_> = (0..4)
        .map(|_| put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield))
        .collect();
    let own = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    enter(&mut g, p, "Portal to Phyrexia");
    passes(&mut g);
    assert_eq!(g.actor().unwrap(), p.other());
    let invalid = g.object_ref(own);
    reject(&mut g, Action::Sacrifice { object: invalid });
    for &c in &theirs[..3] {
        sacrifice(&mut g, c);
    }
    settle(&mut g);
    assert_eq!(g.object_view(theirs[3]).zone, Zone::Battlefield);
    for &c in &theirs[..3] {
        assert_eq!(g.object_view(c).zone, Zone::Graveyard);
    }
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    target(&mut g, Target::Card(theirs[0]));
    settle(&mut g);
    let raised = g.object_view(theirs[0]);
    assert_eq!(raised.controller, p);
    assert!(raised.has_subtype("Phyrexian") && raised.has_subtype("Bear"));
    g.move_object(theirs[0], Zone::Hand);
    assert!(!g.object_view(theirs[0]).has_subtype("Phyrexian"));
}

#[test]
fn refinery_reacts_to_itself_and_other_nontoken_artifacts_in_both_zones() {
    let p = Player::P0;
    let mut g = scenario(p);
    let refinery = put(&mut g, p, "Slagstone Refinery", Zone::Battlefield);
    let other = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
    let opp = put(&mut g, p.other(), "Goldvein Pick", Zone::Battlefield);
    g.move_object(other, Zone::Hand);
    g.move_object(opp, Zone::Graveyard);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    g.move_object(other, Zone::Battlefield);
    g.move_object(other, Zone::Exile);
    g.prepare_triggers();
    settle(&mut g);
    let token = g
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.card == Card::from_catalogue_id(6972))
        .unwrap();
    assert!(token.tapped);
    g.move_object(token.id, Zone::Exile);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    g.move_object(refinery, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(
        g.observe(p)
            .objects
            .iter()
            .filter(|o| o.card == Card::from_catalogue_id(6972)
                && o.zone == Zone::Battlefield
                && o.tapped)
            .count(),
        1
    );
}
