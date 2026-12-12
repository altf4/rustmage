use super::spells_and_activations::{choose_target, commit_cost};
use super::*;

fn matches_token(g: &Game, definition: u16) -> usize {
    g.state
        .objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield && o.card == Card::from_catalogue_id(definition))
        .count()
}
fn choose_object(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    choose(
        g,
        |a| matches!(a,Action::Sacrifice{object:r}|Action::ChooseEffectObject{object:r}|Action::SelectResolutionExile{object:r} if *r==object),
    );
}
fn mode(g: &mut Game, index: u16) {
    act(g, Action::ChooseMode { mode: index });
}
fn die(g: &mut Game, id: CardId) {
    g.move_object(id, Zone::Graveyard);
    g.prepare_triggers();
}

#[test]
fn modal_spells_and_creatures_obey_the_selected_modes_and_relation() {
    let p = Player::P0;
    for selected in [0, 1] {
        let mut g = scenario(p);
        let creature = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let enchant = put(&mut g, p.other(), "Tempered in Solitude", Zone::Battlefield);
        let source = put(&mut g, p, "Debt to the Kami", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: source });
        mode(&mut g, selected);
        choose_target(&mut g, Target::Player(p.other()));
        pay(&mut g);
        pair(&mut g);
        let victim = if selected == 0 { creature } else { enchant };
        if !g.on_battlefield(victim) {
            assert_eq!(g.object_view(victim).zone, Zone::Exile);
        } else {
            choose_object(&mut g, victim);
        }
        settle(&mut g);
        assert_eq!(g.object_view(victim).zone, Zone::Exile);
    }
    for selected in [0, 1] {
        let mut g = scenario(p);
        let ninja = put(&mut g, p, "Dokuchi Silencer", Zone::Graveyard);
        let source = put(&mut g, p, "Kami of Restless Shadows", Zone::Hand);
        cast(&mut g, source, None);
        pair(&mut g);
        mode(&mut g, selected);
        choose_target(&mut g, Target::Card(ninja));
        settle(&mut g);
        assert_eq!(
            g.object_view(ninja).zone,
            if selected == 0 {
                Zone::Hand
            } else {
                Zone::Library
            }
        );
        if selected == 1 {
            assert_eq!(g.state.players[p.index()].library.last(), Some(&ninja));
        }
    }
    let mut g = scenario(p);
    let source = put(&mut g, p, "Soul Transfer", Zone::Hand);
    let creature = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let grave = put(&mut g, p, "Dokuchi Silencer", Zone::Graveyard);
    let artifact = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    let mut short = g.clone();
    act(&mut short, Action::AnnounceCast { card: source });
    reject(&mut short, Action::ChooseMode { mode: 2 });
    put(&mut g, p, "Tempered in Solitude", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card: source });
    mode(&mut g, 2);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    choose_target(&mut g, Target::Card(grave));
    pay(&mut g);
    g.move_object(artifact, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Exile);
    assert_eq!(g.object_view(grave).zone, Zone::Hand);
}

#[test]
fn soul_transfers_single_and_combined_choices_determine_rikus_available_modes() {
    let p = Player::P1;
    let mut base = scenario(p);
    let riku = put(&mut base, p, "Riku of Many Paths", Zone::Battlefield);
    let spell = put(&mut base, p, "Soul Transfer", Zone::Hand);
    let victim = put(&mut base, p.other(), "Bear Cub", Zone::Battlefield);
    let grave = put(&mut base, p, "Dokuchi Silencer", Zone::Graveyard);
    put(&mut base, p, "Swiftfoot Boots", Zone::Battlefield);
    put(&mut base, p, "Tempered in Solitude", Zone::Battlefield);
    act(&mut base, Action::AnnounceCast { card: spell });
    for selected in [0, 1, 2] {
        let mut g = base.clone();
        mode(&mut g, selected);
        if selected != 1 {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(victim),
                },
            );
        }
        if selected != 0 {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(grave),
                },
            );
        }
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        while matches!(g.state.pending, Pending::Priority) && !g.state.stack.is_empty() {
            act(&mut g, Action::Pass);
        }
        let double = Action::ChooseMode { mode: 6 };
        if selected == 2 {
            act(&mut g, double);
        } else {
            reject(&mut g, double);
            mode(&mut g, 2);
        }
        settle(&mut g);
        assert_eq!(g.counter_count(riku, CounterKind::PlusOne), 1);
        assert!(g.keywords(riku).contains(Keywords::TRAMPLE));
        assert_eq!(
            g.controlled_token_ids(p)
                .filter(|id| g.has_subtype(*id, "Bird"))
                .count(),
            usize::from(selected == 2)
        );
        assert_eq!(
            g.object_view(victim).zone,
            if selected == 1 {
                Zone::Battlefield
            } else {
                Zone::Exile
            }
        );
        assert_eq!(
            g.object_view(grave).zone,
            if selected == 0 {
                Zone::Graveyard
            } else {
                Zone::Hand
            }
        );
    }
}

#[test]
fn opponents_choose_sacrifices_discards_and_replacements() {
    let p = Player::P1;
    let mut g = scenario(p);
    let foe = p.other();
    let creature = put(&mut g, foe, "Bear Cub", Zone::Battlefield);
    let source = put(&mut g, p, "Invoke Despair", Zone::Hand);
    cast(&mut g, source, Some(Target::Player(foe)));
    pair(&mut g);
    if g.on_battlefield(creature) {
        choose_object(&mut g, creature);
    }
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(g.state.players[foe.index()].life, 16);
    assert_eq!(g.hand_count(p), 2);
    let lighter = put(&mut g, p, "Gravelighter", Zone::Hand);
    cast(&mut g, lighter, None);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 3);
    assert!(g.keywords(lighter).contains(Keywords::FLYING));
    let mut fresh = scenario(p);
    let bear = put(&mut fresh, foe, "Bear Cub", Zone::Battlefield);
    let fresh_lighter = put(&mut fresh, p, "Gravelighter", Zone::Hand);
    cast(&mut fresh, fresh_lighter, None);
    pair(&mut fresh);
    pair(&mut fresh);
    for _ in 0..2 {
        let selected = if fresh.actor() == Some(p) {
            fresh_lighter
        } else {
            bear
        };
        if matches!(fresh.state.pending, Pending::Priority) {
            break;
        }
        choose_object(&mut fresh, selected);
    }
    settle(&mut fresh);
    assert_eq!(fresh.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(fresh.object_view(fresh_lighter).zone, Zone::Graveyard);
    let ninja = put(&mut g, p, "Dokuchi Silencer", Zone::Battlefield);
    let d1 = put(&mut g, foe, "Forest", Zone::Hand);
    let d2 = put(&mut g, foe, "Mountain", Zone::Hand);
    let spell = put(&mut g, p, "Kaito's Pursuit", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(foe)));
    pair(&mut g);
    for card in [d1, d2] {
        if g.object_view(card).zone == Zone::Hand {
            act(&mut g, Action::Discard { card });
        }
    }
    settle(&mut g);
    assert_eq!(g.hand_count(foe), 0);
    assert!(g.keywords(ninja).contains(Keywords::MENACE));
    assert!(!g.keywords(lighter).contains(Keywords::MENACE));
}

#[test]
fn legendary_triggers_use_exact_exiles_deaths_and_token_names() {
    let p = Player::P0;
    for selected in [0, 1] {
        let mut g = scenario(p);
        let dragon = put(&mut g, p, "Atsushi, the Blazing Sky", Zone::Battlefield);
        assert!(
            g.keywords(dragon)
                .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
        );
        let top = put(&mut g, p, "Mountain", Zone::Library);
        die(&mut g, dragon);
        mode(&mut g, selected);
        settle(&mut g);
        if selected == 0 {
            assert_eq!(g.object_view(top).zone, Zone::Exile);
        } else {
            assert_eq!(matches_token(&g, 5302), 3);
        }
    }
    for selected in [0, 1] {
        let mut g = scenario(p);
        let dragon = put(&mut g, p, "Junji, the Midnight Sky", Zone::Battlefield);
        let bear = put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
        let cards = [
            put(&mut g, p.other(), "Forest", Zone::Hand),
            put(&mut g, p.other(), "Forest", Zone::Hand),
        ];
        die(&mut g, dragon);
        mode(&mut g, selected);
        if selected == 1 {
            choose_target(&mut g, Target::Card(bear));
        }
        pair(&mut g);
        if selected == 0 {
            for card in cards {
                if g.object_view(card).zone == Zone::Hand {
                    act(&mut g, Action::Discard { card });
                }
            }
        }
        settle(&mut g);
        if selected == 1 {
            assert_eq!(g.object_view(bear).controller, p);
            assert!(g.on_battlefield(bear));
            assert_eq!(g.state.players[p.index()].life, 18);
        } else {
            assert_eq!(g.state.players[p.other().index()].life, 18);
            assert_eq!(g.hand_count(p.other()), 0);
        }
    }
    let mut g = scenario(p);
    let oni = put(&mut g, p, "Hidetsugu, Devouring Chaos", Zone::Battlefield);
    let top = put(&mut g, p, "Hill Giant", Zone::Library);
    act(&mut g, activate(oni, 1));
    pay(&mut g);
    pair(&mut g);
    choose_target(&mut g, Target::Player(p.other()));
    assert_eq!(g.object_view(top).zone, Zone::Exile);
    assert_eq!(
        g.state.stack.last().unwrap().reflexive_target_limit,
        Some(4)
    );
    assert_eq!(g.observe(p).paid_exile_allowances.len(), 1);
    g.move_object(top, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 16);
    let rider = put(&mut g, p, "Tatsunari, Toad Rider", Zone::Battlefield);
    for i in 0..2 {
        let enchant = put(&mut g, p, "Tempered in Solitude", Zone::Hand);
        cast(&mut g, enchant, None);
        settle(&mut g);
        assert_eq!(matches_token(&g, 7503), 1);
        assert_eq!(g.state.players[p.other().index()].life, 16 - i);
    }
    let frog = g
        .state
        .objects
        .iter()
        .position(|o| o.card == Card::from_catalogue_id(7503))
        .unwrap() as CardId;
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
    act(&mut g, activate(rider, 0));
    let green = g
        .observe(p)
        .cost_choices
        .into_iter()
        .find(|option| option.cost.colored[4] == 1)
        .unwrap();
    act(&mut g, Action::ChooseActivationCost { cost: green.index });
    choose_target(&mut g, Target::Card(frog));
    pay(&mut g);
    settle(&mut g);
    for id in [rider, frog] {
        assert!(
            g.keywords(id)
                .contains(Keywords::ONLY_FLYING_OR_REACH_BLOCKERS)
        );
    }
}

#[test]
fn artifact_entries_sacrifices_and_delayed_returns() {
    let p = Player::P1;
    let mut g = scenario(p);
    let reactor = put(&mut g, p, "Dragonspark Reactor", Zone::Hand);
    cast(&mut g, reactor, None);
    settle(&mut g);
    assert_eq!(g.counter_count(reactor, CounterKind::Charge), 1);
    let synth = put(&mut g, p, "Experimental Synthesizer", Zone::Hand);
    let top = put(&mut g, p, "Mountain", Zone::Library);
    cast(&mut g, synth, None);
    pair(&mut g);
    place_simultaneous_triggers(&mut g, None);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Exile);
    assert_eq!(g.counter_count(reactor, CounterKind::Charge), 2);
    let bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    act(&mut g, activate(reactor, 0));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    choose_target(&mut g, Target::Card(bear));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    let next = put(&mut g, p, "Forest", Zone::Library);
    act(&mut g, activate(synth, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(matches_token(&g, 7493), 1);
    assert_eq!(g.object_view(next).zone, Zone::Exile);
    let boots = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    let target = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let entry = put(&mut g, p, "Explosive Entry", Zone::Hand);
    announce(&mut g, entry, &[Target::Card(boots), Target::Card(target)]);
    settle(&mut g);
    assert_eq!(g.object_view(boots).zone, Zone::Graveyard);
    assert_eq!(g.counter_count(target, CounterKind::PlusOne), 1);
    let kami = put(&mut g, p, "Kami of Industry", Zone::Hand);
    cast(&mut g, kami, None);
    pair(&mut g);
    choose_target(&mut g, Target::Card(boots));
    settle(&mut g);
    assert!(g.on_battlefield(boots) && g.keywords(boots).contains(Keywords::HASTE));
    g.begin_step(Step::End);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(boots).zone, Zone::Graveyard);
    let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Return to Action", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 1];
    cast(&mut g, spell, Some(Target::Card(victim)));
    settle(&mut g);
    assert_eq!(stats(&g, victim), (4, 3));
    assert!(g.keywords(victim).contains(Keywords::LIFELINK));
    g.change_controller(g.object_ref(victim), p);
    die(&mut g, victim);
    let mut changed = g.clone();
    changed.move_object(victim, Zone::Exile);
    changed.move_object(victim, Zone::Graveyard);
    settle(&mut changed);
    assert_eq!(changed.object_view(victim).zone, Zone::Graveyard);
    settle(&mut g);
    assert!(g.object_view(victim).tapped && g.on_battlefield(victim));
    assert_eq!(g.object_view(victim).controller, p.other());
    let mut car = scenario(p);
    let vehicle = put(&mut car, p, "Mukotai Soulripper", Zone::Battlefield);
    let pilot = put(&mut car, p, "Bear Cub", Zone::Battlefield);
    act(&mut car, activate(vehicle, 0));
    if matches!(car.state.pending, Pending::PayCosts { .. }) {
        pay(&mut car);
    }
    let object = car.object_ref(pilot);
    act(&mut car, Action::ChooseCrewer { object });
    act(&mut car, Action::FinishCrew);
    settle(&mut car);
    assert_eq!(stats(&car, vehicle), (4, 3));
    car.begin_step(Step::BeginCombat);
    pair(&mut car);
    act(&mut car, Action::Attack { card: vehicle });
    act(&mut car, Action::FinishAttackers);
    pair(&mut car);
    choose_object(&mut car, pilot);
    settle(&mut car);
    assert_eq!(stats(&car, vehicle), (5, 4));
    assert!(car.keywords(vehicle).contains(Keywords::MENACE));
}

#[test]
fn voltage_surge_and_smelter_reward_only_paid_artifacts() {
    let p = Player::P1;
    let mut g = scenario(p);
    let victim = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
    let boots = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    let spell = put(&mut g, p, "Voltage Surge", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    for (route, damage) in [
        (AdditionalCostRoute::Nonmana, 4),
        (AdditionalCostRoute::Mana, 2),
    ] {
        let mut b = g.clone();
        let choice = b
            .observe(p)
            .cost_choices
            .into_iter()
            .find(|c| c.additional_cost_route == Some(route))
            .unwrap();
        act(&mut b, Action::ChooseSpellCost { cost: choice.index });
        choose_target(&mut b, Target::Card(victim));
        commit_cost(&mut b, boots);
        settle(&mut b);
        assert_eq!(b.object_view(victim).damage, damage);
        assert_eq!(b.on_battlefield(boots), damage == 2);
    }
    let mut g = scenario(p);
    let smelter = put(&mut g, p, "Sokenzan Smelter", Zone::Battlefield);
    let boots = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    g.begin_step(Step::BeginCombat);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    g.prepare_triggers();
    pair(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(matches_token(&decline, 7496), 0);
    let object = g.object_ref(boots);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut g, Action::ChooseAdditionalCost { object });
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    settle(&mut g);
    assert_eq!(matches_token(&g, 7496), 1);
    assert!(g.on_battlefield(smelter));
    assert_eq!(g.object_view(boots).zone, Zone::Graveyard);
}

#[test]
fn hidetsugu_can_sacrifice_itself_to_scry_and_exiling_a_land_only_grants_the_play() {
    let p = Player::P1;
    let mut g = scenario(p);
    let oni = put(&mut g, p, "Hidetsugu, Devouring Chaos", Zone::Battlefield);
    let second = put(&mut g, p, "Hill Giant", Zone::Library);
    let top = put(&mut g, p, "Mountain", Zone::Library);
    let mut land = g.clone();
    act(&mut land, activate(oni, 1));
    pay(&mut land);
    settle(&mut land);
    assert_eq!(land.state.players[p.other().index()].life, 20);
    let allowance = land.observe(p).paid_exile_allowances.remove(0);
    let object = land.object_ref(top);
    act(
        &mut land,
        Action::PlayExileAllowanceLand {
            object,
            allowance: allowance.id,
        },
    );
    assert!(land.on_battlefield(top));
    assert!(land.observe(p).paid_exile_allowances.is_empty());
    let mut empty = g.clone();
    for id in empty.state.players[p.index()].library.clone() {
        empty.move_object(id, Zone::Graveyard);
    }
    act(&mut empty, activate(oni, 1));
    pay(&mut empty);
    settle(&mut empty);
    assert!(empty.observe(p).paid_exile_allowances.is_empty());
    assert_eq!(empty.state.players[p.other().index()].life, 20);
    act(&mut g, activate(oni, 0));
    commit_cost(&mut g, oni);
    assert_eq!(g.object_view(oni).zone, Zone::Graveyard);
    pair(&mut g);
    assert!(g.observe(p.other()).library_choice.is_none());
    assert_eq!(g.observe(p).library_choice.unwrap().remaining.len(), 2);
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: second,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].library.last(), Some(&second));
    assert_eq!(g.state.players[p.index()].library[0], top);
}

#[test]
fn tatsunari_can_target_a_kindred_frog_vehicle_before_it_becomes_a_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let rider = put(&mut g, p, "Tatsunari, Toad Rider", Zone::Battlefield);
    let car = put(&mut g, p, "Brute Suit", Zone::Battlefield);
    let theirs = put(&mut g, p.other(), "Brute Suit", Zone::Battlefield);
    let pilot = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let ground = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let flying = put(&mut g, p.other(), "Vampire Nighthawk", Zone::Battlefield);
    g.add_characteristics_to(
        &[g.object_ref(car), g.object_ref(theirs)],
        CharacteristicAddition {
            card_types: 128,
            creature_types: &["Frog"],
            colors: 0,
            duration: AnimationDuration::Permanent,
        },
    );
    assert!(!g.is_creature(car));
    assert!(g.has_subtype(car, "Frog"));
    act(&mut g, activate(rider, 0));
    let blue = g
        .observe(p)
        .cost_choices
        .into_iter()
        .find(|option| option.cost.colored[1] == 1)
        .unwrap();
    act(&mut g, Action::ChooseActivationCost { cost: blue.index });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(theirs),
        },
    );
    choose_target(&mut g, Target::Card(car));
    pay(&mut g);
    settle(&mut g);
    act(&mut g, activate(car, 0));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    let object = g.object_ref(pilot);
    act(&mut g, Action::ChooseCrewer { object });
    act(&mut g, Action::FinishCrew);
    settle(&mut g);
    assert!(
        g.keywords(car)
            .contains(Keywords::ONLY_FLYING_OR_REACH_BLOCKERS)
    );
    g.begin_step(Step::BeginCombat);
    pair(&mut g);
    act(&mut g, Action::Attack { card: car });
    act(&mut g, Action::FinishAttackers);
    pair(&mut g);
    reject(
        &mut g,
        Action::Block {
            attacker: car,
            blocker: ground,
        },
    );
    act(
        &mut g,
        Action::Block {
            attacker: car,
            blocker: flying,
        },
    );
}

#[test]
fn dragonspark_reactor_deals_both_sets_of_lifelink_damage_in_one_event() {
    let p = Player::P0;
    let mut g = scenario(p);
    let reactor = put(&mut g, p, "Dragonspark Reactor", Zone::Hand);
    cast(&mut g, reactor, None);
    settle(&mut g);
    let boots = put(&mut g, p, "Swiftfoot Boots", Zone::Hand);
    cast(&mut g, boots, None);
    settle(&mut g);
    assert_eq!(g.counter_count(reactor, CounterKind::Charge), 2);
    let animate = put(&mut g, p, "Mightstone's Animation", Zone::Hand);
    cast(&mut g, animate, Some(Target::Card(reactor)));
    settle(&mut g);
    let lifelink = put(&mut g, p, "Take Up the Shield", Zone::Hand);
    cast(&mut g, lifelink, Some(Target::Card(reactor)));
    settle(&mut g);
    assert!(g.keywords(reactor).contains(Keywords::LIFELINK));
    let cat = put(&mut g, p, "Ajani's Pridemate", Zone::Battlefield);
    let bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    act(&mut g, activate(reactor, 0));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    choose_target(&mut g, Target::Card(bear));
    pay(&mut g);
    assert_eq!(g.object_view(reactor).zone, Zone::Graveyard);
    let mut shielded = g.clone();
    shielded.add_counter(bear, CounterKind::Shield, 1);
    settle(&mut shielded);
    assert_eq!(shielded.state.players[p.index()].life, 22);
    assert_eq!(shielded.state.players[p.other().index()].life, 18);
    assert_eq!(shielded.counter_count(bear, CounterKind::Shield), 0);
    assert_eq!(shielded.object_view(bear).zone, Zone::Battlefield);
    assert_eq!(shielded.object_view(bear).damage, 0);
    assert_eq!(shielded.counter_count(cat, CounterKind::PlusOne), 1);
    let mut partial = g.clone();
    partial.move_object(bear, Zone::Hand);
    settle(&mut partial);
    assert_eq!(partial.state.players[p.index()].life, 22);
    assert_eq!(partial.counter_count(cat, CounterKind::PlusOne), 1);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 24);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(g.counter_count(cat, CounterKind::PlusOne), 1);
}
