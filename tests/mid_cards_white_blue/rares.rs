use super::*;
#[test]
fn spectral_adversary_can_phase_out_fewer_than_its_paid_count() {
    let who = Player::P0;
    let mut g = scenario(who);
    let source = put(&mut g, who, "Spectral Adversary", Zone::Hand);
    let creature = put(&mut g, who.other(), "Bear Cub", Zone::Battlefield);
    let artifact = put(&mut g, who, "Candy Trail", Zone::Battlefield);
    let enchantment = put(&mut g, who.other(), "Leyline of Hope", Zone::Battlefield);
    let island = put(&mut g, who, "Island", Zone::Battlefield);
    let select = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };
    cast(&mut g, source, None);
    g.state.players[who.index()].mana = [0, 1, 0, 0, 0, 2];
    for _ in 0..4 {
        act(&mut g, Action::Pass);
    }
    reject(&mut g, Action::ChooseX { value: 3 });
    act(&mut g, Action::ChooseX { value: 2 });
    let payment = Action::PayResolutionMana {
        payment: [0, 2, 0, 0, 0, 2],
    };
    reject(&mut g, payment.clone());
    act(&mut g, Action::TapMana { card: island });
    act(&mut g, payment);
    assert_eq!(g.state.players[who.index()].mana, [0; 6]);
    assert!(g.object_view(island).tapped);
    let snap = g.snapshot();
    assert!(
        g.keywords(source)
            .contains(Keywords::FLYING.union(Keywords::FLASH))
    );
    let mut zero = g.clone();
    act(&mut zero, Action::FinishTargets);
    assert!(zero.state.stack.last().unwrap().targets.is_empty());
    settle(&mut zero);
    assert_eq!(zero.counter_count(source, CounterKind::PlusOne), 2);
    let mut one = g.clone();
    act(&mut one, select(enchantment));
    act(&mut one, Action::FinishTargets);
    settle(&mut one);
    assert_eq!(one.object_view(enchantment).zone, Zone::PhasedOut);
    assert_eq!(one.counter_count(source, CounterKind::PlusOne), 2);
    reject(&mut g, select(source));
    reject(&mut g, select(island));
    let mut indexed = g.clone();
    let i = g
        .legal_actions()
        .iter()
        .position(|a| *a == select(creature))
        .unwrap();
    indexed.apply_index(who, indexed.revision(), i).unwrap();
    act(&mut g, select(creature));
    assert_eq!(indexed.snapshot(), g.snapshot());
    reject(&mut g, select(creature));
    act(&mut g, select(artifact));
    reject(&mut g, select(enchantment));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    assert_eq!(g.state.stack.last().unwrap().targets.len(), 2);
    let mut stale = g.clone();
    stale.move_object(creature, Zone::Hand);
    stale.move_object(artifact, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.counter_count(source, CounterKind::PlusOne), 0);
    g.move_object(creature, Zone::Hand);
    g.move_object(creature, Zone::Battlefield);
    g.move_object(source, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Hand);
    assert_eq!(g.object_view(artifact).zone, Zone::PhasedOut);
    assert_eq!(g.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 0);
    g.restore(&snap).unwrap();
    assert_eq!(g.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 0);
    assert!(g.legal_actions().contains(&select(creature)));
}

#[test]
fn intrepid_adversary_uses_paid_valor_counters_as_a_live_team_bonus() {
    let p = Player::P0;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Intrepid Adversary", Zone::Hand);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    cast(&mut g, id, None);
    g.state.players[p.index()].mana = [2, 0, 0, 0, 0, 3];
    for _ in 0..4 {
        act(&mut g, Action::Pass);
    }
    let parent = g.snapshot();
    reject(&mut g, Action::ChooseX { value: 3 });
    act(&mut g, Action::ChooseX { value: 0 });
    assert!(g.state.stack.is_empty());
    g.restore(&parent).unwrap();
    act(&mut g, Action::ChooseX { value: 2 });
    let mut declined = g.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    assert!(declined.state.stack.is_empty());
    let payment = Action::PayResolutionMana {
        payment: [2, 0, 0, 0, 0, 2],
    };
    let mut indexed = g.clone();
    let i = indexed
        .legal_actions()
        .iter()
        .position(|a| a == &payment)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), i).unwrap();
    act(&mut g, payment);
    assert_eq!(g.snapshot(), indexed.snapshot());
    assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 0, 0, 1]);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].x, Some(2));
    assert_eq!(g.counter_count(id, CounterKind::Valor), 0);
    settle(&mut g);
    assert_eq!(g.counter_count(id, CounterKind::Valor), 2);
    assert_eq!(stats(&g, bear), (4, 4));
    assert_eq!(stats(&g, id), (5, 3));
    assert!(g.keywords(id).contains(Keywords::LIFELINK));
    g.move_object(id, Zone::Exile);
    assert_eq!(stats(&g, bear), (2, 2));
    indexed.move_object(id, Zone::Exile);
    indexed.move_object(id, Zone::Battlefield);
    assert_eq!(indexed.counter_count(id, CounterKind::Valor), 0);
}

#[test]
fn lier_opens_printed_flashback_and_excludes_abilities_from_counter_protection() {
    let provider = Card::from_name("Lier, Disciple of the Drowned").unwrap();

    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, provider, Zone::Battlefield);
    let opt = put(&mut g, p, "Opt", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Opt", Zone::Graveyard);
    let adventure = put(&mut g, p, "Picklock Prankster", Zone::Graveyard);
    let omen = put(&mut g, p, "Dirgur Island Dragon", Zone::Graveyard);
    g.state.active = p.other();
    let normal = |card| Action::AnnounceGrantedFlashback {
        card,
        flash_surcharge: false,
    };
    let face = |card, face| Action::AnnounceFaceFlashback {
        card,
        face,
        flash_surcharge: false,
    };
    reject(&mut g, normal(adventure));
    reject(&mut g, normal(foreign));
    assert!(g.legal_actions().contains(&normal(opt)));
    // Free the Fae is an instant; Skimming/GY timing comes from the selected Omen.
    let action = face(adventure, CastFace::Adventure);
    let snapshot = g.snapshot();
    let mut indexed = g.clone();
    let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, action);
    assert_eq!(indexed.snapshot(), g.snapshot());
    indexed.restore(&snapshot).unwrap();
    indexed.move_object(source, Zone::Hand);
    reject(&mut indexed, face(adventure, CastFace::Adventure));
    pay(&mut g);
    let spell = g.state.stack.last().unwrap().clone();
    assert_eq!(spell.cast.unwrap().face, CastFace::Adventure);
    assert_eq!(spell.cast.unwrap().method, CastMethod::GrantedFlashback);
    assert!(!g.counter_stack_item(spell.id, false));
    g.move_object(source, Zone::Hand);
    assert!(g.counter_stack_item(spell.id, false));
    assert_eq!(g.object_view(adventure).zone, Zone::Exile);
    let mut own = scenario(p);
    spawn(&mut own, p, provider, Zone::Battlefield);
    let id = spawn(&mut own, p, indexed.object_view(omen).card, Zone::Graveyard);
    assert!(own.legal_actions().contains(&face(id, CastFace::Omen)));
}

#[test]
fn surveillance_excludes_the_enchanted_player_and_counts_curses_on_resolution() {
    let curse = Card::from_name("Curse of Surveillance").unwrap();

    let p = Player::P1;
    let mut g = scenario(p);
    let first = spawn(&mut g, p.other(), curse, Zone::Battlefield);
    g.state.objects[first as usize].attached_to_player = Some(p);
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    let second = spawn(&mut g, p, curse, Zone::Battlefield);
    g.state.objects[second as usize].attached_to_player = Some(p);
    g.state.objects[first as usize].attached_to_player = Some(p.other());
    put(&mut g, p.other(), "Forest", Zone::Library);
    let draws = g.state.players[p.other().index()].cards_drawn_this_turn;
    settle(&mut g);
    assert_eq!(
        g.state.players[p.other().index()].cards_drawn_this_turn,
        draws + 1
    );
}
#[test]
fn silence_names_taxes_and_may_sacrifice_for_a_draw() {
    use rustmage_core::CardName;
    let p = Player::P0;
    let mut g = scenario(p);
    let aura = put(&mut g, p, "Curse of Silence", Zone::Hand);
    cast(&mut g, aura, Some(Target::Player(p)));
    resolve_top(&mut g);
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(CardName::from_name("Bear Cub").unwrap()),
        },
    );
    settle(&mut g);
    let bear = put(&mut g, p, "Bear Cub", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 1];
    reject(&mut g, Action::AnnounceCast { card: bear });
    g.state.players[0].mana[5] = 3;
    cast(&mut g, bear, None);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    resolve_top(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    settle(&mut decline);
    assert_eq!(decline.object_view(aura).zone, Zone::Battlefield);
    assert_eq!(decline.hand_count(p), 0);
    let object = g.object_ref(aura);
    act(&mut g, Action::Sacrifice { object });
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(g.hand_count(p), 1);
}
#[test]
fn enduring_angel_replaces_lethal_life_loss_and_enforcer_doubles_life() {
    let p = Player::P0;
    let mut g = scenario(p);
    let angel = put(&mut g, p, "Enduring Angel", Zone::Hand);
    cast(&mut g, angel, None);
    settle(&mut g);
    assert!(g.player_has_hexproof(&g, p));
    assert!(
        g.keywords(angel)
            .contains(Keywords::FLYING.union(Keywords::DOUBLE_STRIKE))
    );
    g.lose_life(p, 18);
    assert_eq!(
        g.object_view(angel).card,
        Card::from_name("Enduring Angel").unwrap()
    );
    g.lose_life(p, 6);
    assert_eq!(g.state.players[0].life, 3);
    assert!(g.player_has_hexproof(&g, p));
    assert_eq!(
        g.object_view(angel).card,
        Card::from_name("Angelic Enforcer").unwrap()
    );
    assert_eq!(stats(&g, angel), (3, 3));
    assert!(g.keywords(angel).contains(Keywords::FLYING));
    g.state.objects[angel as usize].summoning_sick = false;
    attack(&mut g, angel);
    resolve_top(&mut g);
    assert_eq!(g.state.players[0].life, 6);
    assert_eq!(stats(&g, angel), (6, 6));
}
#[test]
fn sigardas_splendor_compares_then_replaces_its_life_note() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Sigarda's Splendor", Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    assert_eq!(g.source_life_note(g.object_ref(source)), Some(20));
    g.lose_life(p, 3);
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!(g.source_life_note(g.object_ref(source)), Some(17));
    let c = put(&mut g, p, "Cathar Commando", Zone::Hand);
    cast(&mut g, c, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 18);
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(g.source_life_note(g.object_ref(source)), Some(18));
}
#[test]
fn adeline_counts_its_army_and_creates_one_attacking_human() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let id = put(&mut g, p, "Adeline, Resplendent Cathar", Zone::Hand);
    assert_eq!(stats(&g, id), (1, 4));
    cast(&mut g, id, None);
    settle(&mut g);
    assert_eq!(stats(&g, id), (2, 4));
    assert!(g.keywords(id).contains(Keywords::VIGILANCE));
    attack(&mut g, bear);
    resolve_top(&mut g);
    let def = CombatDefender::Player(p.other());
    if g.state.pending != Pending::Priority && tokens(&g, p, Card(5254)).is_empty() {
        choose(
            &mut g,
            |a| matches!(a,Action::ChooseMobilizeDefender{defender}|Action::ChooseEntryAttackingDefender{defender} if *defender==def),
        );
    }
    let list = tokens(&g, p, Card(5254));
    assert_eq!(list.len(), 1);
    assert!(g.object_view(list[0]).tapped);
    assert!(
        g.state
            .attackers
            .iter()
            .any(|a| a.card == list[0] && a.defender == Some(def))
    );
    assert_eq!(stats(&g, id), (3, 4));
}
