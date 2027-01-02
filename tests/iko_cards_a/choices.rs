use super::*;
use rustmage_core::engine::temporary_copy::CopyDeadline;

#[test]
fn fight_as_one_offers_only_legal_combinations_and_protects_the_selected_allies_for_a_turn() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = hand(&mut g, p, "Fight as One");
    let start = Action::AnnounceCast { card: spell };
    let their_human = field(&mut g, p.other(), "Checkpoint Officer");
    let their_beast = field(&mut g, p.other(), "Maned Serval");
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
    reject(&mut g, start.clone());
    let human = field(&mut g, p, "Checkpoint Officer");
    let mut single = g.clone();
    act(&mut single, start.clone());
    reject(&mut single, Action::ChooseMode { mode: 1 });
    reject(&mut single, Action::ChooseMode { mode: 2 });
    let beast = field(&mut g, p, "Maned Serval");
    act(&mut g, start);
    reject(&mut g, Action::ChooseMode { mode: 3 });
    for mode in [0, 1, 2] {
        let mut chosen = branch(g.clone(), Action::ChooseMode { mode });
        if mode != 1 {
            reject(&mut chosen, target(their_human));
            reject(&mut chosen, target(beast));
            act(&mut chosen, target(human));
        }
        if mode != 0 {
            reject(&mut chosen, target(their_beast));
            reject(&mut chosen, target(human));
            act(&mut chosen, target(beast));
        }
        complete(&mut chosen);
        assert_eq!(chosen.state.players[p.index()].mana, [0; 6]);
        if mode == 2 {
            for (lost, live) in [(human, beast), (beast, human)] {
                let mut interrupted = chosen.clone();
                interrupted.record_control(interrupted.object_ref(lost), p.other(), None);
                settle(&mut interrupted);
                assert_eq!(stats(&interrupted, lost), stats(&g, lost));
                assert!(
                    !interrupted
                        .keywords(lost)
                        .contains(Keywords::INDESTRUCTIBLE)
                );
                assert!(
                    interrupted
                        .keywords(live)
                        .contains(Keywords::INDESTRUCTIBLE)
                );
                assert_eq!(stats(&interrupted, live).0, 2);
            }
        }
        settle(&mut chosen);
        for (id, protect) in [
            (human, mode != 1),
            (beast, mode != 0),
            (their_human, false),
            (their_beast, false),
        ] {
            let (power, toughness) = stats(&g, id);
            let boost = i128::from(protect);
            assert_eq!(stats(&chosen, id), (power + boost, toughness + boost));
            assert_eq!(
                chosen.keywords(id).contains(Keywords::INDESTRUCTIBLE),
                protect
            );
        }
        let mut swept = chosen.clone();
        let wrath = put(&mut swept, p, "Day of Judgment", Zone::Hand);
        swept.state.players[p.index()].mana = [2, 0, 0, 0, 0, 2];
        cast(&mut swept, wrath, None);
        settle(&mut swept);
        assert_eq!(swept.on_battlefield(human), mode != 1);
        assert_eq!(swept.on_battlefield(beast), mode != 0);
        next_main(&mut chosen);
        for id in [human, beast] {
            assert_eq!(stats(&chosen, id), stats(&g, id));
            assert!(!chosen.keywords(id).contains(Keywords::INDESTRUCTIBLE));
        }
    }
}

#[test]
fn light_of_hope_can_always_gain_life_and_its_other_modes_take_different_targets() {
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
    let spell = hand(&mut g, p, "Light of Hope");
    let mut empty = g.clone();
    act(&mut empty, Action::AnnounceCast { card: spell });
    for mode in [1, 2] {
        reject(&mut empty, Action::ChooseMode { mode });
    }
    act(&mut empty, Action::ChooseMode { mode: 0 });
    pay(&mut empty);
    settle(&mut empty);
    assert_eq!(empty.state.players[p.index()].life, STARTING_LIFE + 4);
    assert_eq!(empty.state.players[p.other().index()].life, STARTING_LIFE);
    let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let enchantment = field(&mut g, p.other(), "Sanctuary Lockdown");
    act(&mut g, Action::AnnounceCast { card: spell });
    for (mode, chosen, wrong) in [
        (1, enchantment, ally),
        (2, ally, enchantment),
        (2, foe, enchantment),
    ] {
        let mut path = branch(g.clone(), Action::ChooseMode { mode });
        reject(&mut path, target(wrong));
        act(&mut path, target(chosen));
        complete(&mut path);
        assert_eq!(path.state.players[p.index()].mana, [0; 6]);
        let mut stale = path.clone();
        stale.move_object(chosen, Zone::Exile);
        stale.move_object(chosen, Zone::Battlefield);
        settle(&mut stale);
        assert!(stale.on_battlefield(chosen));
        assert_eq!(stale.counter_count(chosen, CounterKind::PlusOne), 0);
        settle(&mut path);
        assert_eq!(path.state.players[p.index()].life, STARTING_LIFE);
        assert_eq!(path.on_battlefield(enchantment), mode == 2);
        if mode == 2 {
            next_main(&mut path);
            assert_eq!(path.counter_count(chosen, CounterKind::PlusOne), 1);
        }
    }
}

fn pick(g: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: g.object_ref(card),
    }
}

#[test]
fn snapdax_uses_actual_colors_and_public_ordered_choices_before_sacrificing_all_other_nonlands() {
    let p = Player::P1;
    let mut g = scenario(p);
    let both = put(&mut g, p, "Gingerbrute", Zone::Battlefield);
    let land = put(&mut g, p, "Scene of the Crime", Zone::Battlefield);
    let enchantment = field(&mut g, p, "Sanctuary Lockdown");
    let unwanted = field(&mut g, p, "Escape Protocol");
    let walker = put(&mut g, p, "Kaya the Inexorable", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    let battle = put(&mut g, p.other(), "Invasion of Belenon", Zone::Battlefield);
    g.add_counter(battle, CounterKind::Defense, 5);
    g.set_battle_protector(g.object_ref(battle), p);
    let own = field(&mut g, p, "Garrison Cat");
    let opponent = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.state.objects[other as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    let spell = hand(&mut g, p, "Mythos of Snapdax");
    for (mana, second) in [
        ([2, 0, 0, 0, 0, 2], p.other()),
        ([2, 0, 1, 0, 0, 1], p.other()),
        ([2, 0, 0, 1, 0, 1], p.other()),
        ([2, 0, 1, 1, 0, 0], p),
    ] {
        let mut path = g.clone();
        path.state.players[p.index()].mana = mana;
        cast(&mut path, spell, None);
        assert_eq!(path.state.players[p.index()].mana, [0; 6]);
        pass_pair(&mut path);
        for id in [land, own, battle, opponent] {
            reject(&mut path, pick(&g, id));
        }
        for id in [both, both, enchantment, walker] {
            assert_eq!(path.actor(), Some(p));
            reject(&mut path, Action::FinishEffectChoice);
            if id == enchantment {
                assert!(path.legal_actions().contains(&pick(&g, unwanted)));
            }
            path = branch(path, pick(&g, id));
        }
        assert_eq!(path.actor(), Some(second));
        for viewer in [p, p.other()] {
            let shown = path.observe(viewer).effect_choice.unwrap();
            assert_eq!(
                shown.selected[p.index()],
                [both, both, enchantment, walker].map(|id| g.object_ref(id))
            );
            assert_eq!(
                shown.candidates,
                [opponent, other].map(|id| g.object_ref(id))
            );
        }
        for id in [unwanted, battle, own, other] {
            assert!(path.on_battlefield(id));
        }
        path = branch(path, pick(&g, opponent));
        assert_eq!(path.state.stack.len(), 1);
        for id in [unwanted, battle, own, other] {
            assert_eq!(path.object_view(id).zone, Zone::Graveyard);
        }
        for id in [land, both, enchantment, walker, opponent] {
            assert!(path.on_battlefield(id));
        }
        settle(&mut path);
        assert!(path.observe(p).objects.iter().any(|view| view.is_token()
            && view.zone == Zone::Battlefield
            && view.has_subtype("Soldier")));
    }
}

#[test]
fn snapdax_sacrifices_a_lone_battle_without_offering_a_choice() {
    let p = Player::P0;
    let mut g = scenario(p);
    let battle = put(&mut g, p, "Invasion of Belenon", Zone::Battlefield);
    g.add_counter(battle, CounterKind::Defense, 5);
    g.set_battle_protector(g.object_ref(battle), p.other());
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let spell = hand(&mut g, p, "Mythos of Snapdax");
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.object_view(battle).zone, Zone::Graveyard);
    assert!(g.on_battlefield(land));
}

#[test]
fn swallow_whole_taps_a_fresh_untargeted_payer_and_checks_the_chosen_target_again() {
    let p = Player::P0;
    let mut g = scenario(p);
    let payer = deploy(&mut g, "Maned Serval", [1, 0, 0, 0, 0, 1]);
    g.state.objects[payer as usize].gained_keywords = Keywords::PROTECTION_WHITE;
    let spell = hand(&mut g, p, "Swallow Whole");
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
    let victim = field(&mut g, p.other(), "Crystacean");
    let opponent = field(&mut g, p.other(), "Checkpoint Officer");
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let start = Action::AnnounceCast { card: spell };
    reject(&mut g, start.clone());
    g.state.objects[victim as usize].tapped = true;
    let mut unavailable = g.clone();
    unavailable.state.objects[payer as usize].tapped = true;
    reject(&mut unavailable, start.clone());
    let friendly = field(&mut g, p, "Checkpoint Officer");
    g.state.objects[friendly as usize].tapped = true;
    act(&mut g, start);
    reject(&mut g, target(opponent));
    assert!(g.legal_actions().contains(&target(friendly)));
    act(&mut g, target(victim));
    for id in [land, opponent, victim, friendly] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(payer);
    let mut g = branch(g, Action::ChooseAdditionalCost { object });
    assert!(!g.object_view(payer).tapped);
    pay(&mut g);
    assert!(g.object_view(payer).tapped);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.state.stack[0].targets.len(), 1);
    let mut invalid = g.clone();
    invalid.state.objects[victim as usize].tapped = false;
    settle(&mut invalid);
    assert!(invalid.on_battlefield(victim) && invalid.object_view(payer).tapped);
    assert_eq!(invalid.counter_count(payer, CounterKind::PlusOne), 0);
    let mut blink = g.clone();
    blink.move_object(payer, Zone::Exile);
    blink.move_object(payer, Zone::Battlefield);
    settle(&mut blink);
    assert_eq!(blink.object_view(victim).zone, Zone::Exile);
    assert_eq!(blink.counter_count(payer, CounterKind::PlusOne), 0);
    g.state.objects[payer as usize].tapped = false;
    g.record_control(object, p.other(), None);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    assert_eq!(g.counter_count(payer, CounterKind::PlusOne), 1);
    assert_eq!(g.object_view(payer).controller, p.other());
}

fn copy_spell(g: &mut Game, engine: CardId, spell: CardId) {
    act(
        g,
        Action::AnnounceActivate {
            card: engine,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    act(
        g,
        Action::ChooseTarget {
            target: Target::Spell(spell),
        },
    );
    pay(g);
    pass_pair(g);
}

#[test]
fn copying_swallow_whole_keeps_the_exact_payer_and_can_exile_a_second_creature() {
    let p = Player::P1;
    let mut g = scenario(p);
    let engine = put(&mut g, p, "Lithoform Engine", Zone::Battlefield);
    let payer = field(&mut g, p, "Maned Serval");
    let first = field(&mut g, p, "Crystacean");
    let second = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    for id in [first, second] {
        g.state.objects[id as usize].tapped = true;
    }
    let spell = hand(&mut g, p, "Swallow Whole");
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, target(first));
    let object = g.object_ref(payer);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    copy_spell(&mut g, engine, spell);
    let mut same = g.clone();
    act(&mut same, Action::FinishStackTargets);
    settle(&mut same);
    assert_eq!(same.object_view(first).zone, Zone::Exile);
    assert!(same.on_battlefield(second));
    assert_eq!(same.counter_count(payer, CounterKind::PlusOne), 1);
    let mut g = branch(
        g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(second),
        },
    );
    act(&mut g, Action::FinishStackTargets);
    assert!(g.state.stack.last().unwrap().is_copy);
    assert_eq!(
        g.state
            .stack
            .last()
            .unwrap()
            .event_object
            .as_ref()
            .unwrap()
            .object,
        object
    );
    settle(&mut g);
    for id in [first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.counter_count(payer, CounterKind::PlusOne), 2);
}

fn offer_blink(g: &mut Game, p: Player) {
    let cycling = hand(g, p, "Imposing Vantasaur");
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    act(g, activate(cycling));
    pay(g);
    assert_eq!(g.state.stack.len(), 2);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    pass_pair(g);
}

fn pay_blink(g: Game) -> Game {
    branch(
        g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    )
}

#[test]
fn protocol_waits_for_payment_then_opens_a_separate_targeted_response_before_the_cycle_draw() {
    let p = Player::P1;
    let mut g = scenario(p);
    let protocol = deploy(&mut g, "Escape Protocol", [0, 1, 0, 0, 0, 1]);
    let borrowed = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let rock = put(&mut g, p, "Urza's Sylex", Zone::Battlefield);
    let land = put(&mut g, p, "Island", Zone::Battlefield);
    let top = put(&mut g, p, "Forest", Zone::Library);
    let original = g.object_ref(borrowed);
    g.record_control(original, p, None);
    g.add_counter(borrowed, CounterKind::PlusOne, 1);
    g.state.objects[borrowed as usize].tapped = true;
    let mut foreign = g.clone();
    act(&mut foreign, Action::Pass);
    let cycling = hand(&mut foreign, p.other(), "Imposing Vantasaur");
    cycle(&mut foreign, cycling, [0, 0, 0, 0, 0, 1]);
    assert_eq!(foreign.state.stack.len(), 1);
    settle(&mut foreign);
    assert_eq!(foreign.hand_count(p.other()), 1);
    offer_blink(&mut g, p);
    reject(&mut g, target(borrowed));
    reject(&mut g, Action::PayResolutionMana { payment: [0; 6] });
    let mut decline = branch(g.clone(), Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.state.players[p.index()].mana, [0, 0, 0, 0, 0, 1]);
    assert_eq!(decline.object_ref(borrowed), original);
    assert_eq!(decline.object_view(top).zone, Zone::Hand);
    offer_blink(&mut decline, p);
    let mut artifact = pay_blink(decline);
    let before = artifact.object_ref(rock);
    act(&mut artifact, target(rock));
    pass_pair(&mut artifact);
    assert_ne!(artifact.object_ref(rock), before);
    assert!(artifact.on_battlefield(rock));
    // The Sylex's exile trigger is above the second cycling draw.
    assert_eq!(artifact.state.stack.len(), 2);
    pass_pair(&mut artifact);
    act(&mut artifact, Action::DeclineResolutionMana);
    settle(&mut artifact);
    assert_eq!(artifact.hand_count(p), 2);
    let mut g = pay_blink(g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    for wrong in [enemy, land, protocol] {
        reject(&mut g, target(wrong));
    }
    let mut g = branch(g, target(borrowed));
    assert_eq!(g.state.stack.len(), 2);
    assert_eq!(g.object_ref(borrowed), original);
    let mut interrupted = g.clone();
    act(&mut interrupted, Action::Pass);
    let kill = put(&mut interrupted, p.other(), "Murder", Zone::Hand);
    cast(&mut interrupted, kill, Some(Target::Card(borrowed)));
    settle(&mut interrupted);
    assert_eq!(interrupted.object_view(borrowed).zone, Zone::Graveyard);
    assert_eq!(interrupted.object_view(top).zone, Zone::Hand);
    g.move_object(protocol, Zone::Graveyard);
    pass_pair(&mut g);
    let view = g.object_view(borrowed);
    assert_eq!(
        (view.zone, view.controller, view.tapped),
        (Zone::Battlefield, p.other(), false)
    );
    assert_eq!(view.counters, Counters::default());
    assert_ne!(g.object_ref(borrowed), original);
    assert_eq!(g.object_view(top).zone, Zone::Library);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
}

#[test]
fn protocol_blinks_physical_merge_components_separately_and_leaves_no_token() {
    let p = Player::P0;
    let mut g = scenario(p);
    field(&mut g, p, "Escape Protocol");
    let host = field(&mut g, p, "Maned Serval");
    let other = merge(&mut g, host, "Sea-Dasher Octopus", blue(1), false);
    settle(&mut g);
    let token =
        g.create_token_batch_capture(p, Card::from_catalogue_id(5252), 1, false, None, true)[0]
            .card;
    offer_blink(&mut g, p);
    let mut g = pay_blink(g);
    let mut gone = g.clone();
    act(&mut gone, target(token));
    settle(&mut gone);
    assert_eq!(gone.object_view(token).zone, Zone::Outside);
    act(&mut g, target(host));
    pass_pair(&mut g);
    order_departure(&mut g);
    for _ in 0..2 {
        if !matches!(g.state.pending, Pending::EntryTimestamp { .. }) {
            break;
        }
        choose(&mut g, |a| matches!(a, Action::ChooseEntryTimestamp { .. }));
    }
    settle(&mut g);
    assert!(g.observe(p).merged_permanents.is_empty());
    for id in [host, other] {
        let view = g.object_view(id);
        assert_eq!(
            (view.zone, view.controller, view.tapped),
            (Zone::Battlefield, p, false)
        );
    }
    assert_eq!(g.hand_count(p), 1);
}

const ENHANCED: Mana = [0, 2, 0, 1, 1, 0];
const ORDINARY: Mana = [0, 2, 0, 0, 0, 2];

fn illuna(g: &mut Game, p: Player, id: CardId, mana: Mana) {
    let spell = hand(g, p, "Mythos of Illuna");
    g.state.players[p.index()].mana = mana;
    cast(g, spell, Some(Target::Card(id)));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    pass_pair(g);
}

fn tokens(g: &Game, p: Player) -> Vec<ObjectView> {
    g.observe(p)
        .objects
        .into_iter()
        .filter(|view| view.is_token() && view.zone == Zone::Battlefield && view.controller == p)
        .collect()
}

#[test]
fn illuna_distinguishes_spending_both_colors_and_copies_only_copiable_characteristics() {
    let p = Player::P0;
    let mut g = scenario(p);
    let victim = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let ally = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.add_counter(victim, CounterKind::PlusOne, 2);
    g.state.objects[victim as usize].tapped = true;
    for mana in [ORDINARY, [0, 2, 0, 1, 0, 1], [0, 2, 0, 0, 1, 1]] {
        let mut ordinary = g.clone();
        illuna(&mut ordinary, p, victim, mana);
        settle(&mut ordinary);
        let copies = tokens(&ordinary, p);
        assert_eq!(copies.len(), 1);
        assert!(copies[0].copied_triggers.is_none());
        assert!(!ordinary.object_has_rules_abilities(copies[0].id));
        assert_eq!(copies[0].counters, Counters::default());
        assert_eq!(stats(&ordinary, copies[0].id), (2, 2));
        assert!(!copies[0].tapped);
    }
    illuna(&mut g, p, victim, ENHANCED);
    let copies = tokens(&g, p);
    assert_eq!(copies.len(), 1);
    let first = &copies[0];
    assert!(!first.tapped && first.copied_triggers.is_some());
    assert!(g.object_has_rules_abilities(first.id));
    for id in [first.id, ally] {
        reject(&mut g, target(id));
    }
    let mut decline = branch(g.clone(), Action::FinishTargets);
    settle(&mut decline);
    assert_eq!(decline.object_view(victim).damage, 0);
    illuna(&mut decline, p, first.id, ORDINARY);
    let copies = tokens(&decline, p);
    assert_eq!(copies.len(), 2);
    let inherited = copies.iter().find(|copy| copy.id != first.id).unwrap();
    assert_eq!(inherited.copied_triggers, first.copied_triggers);
    assert!(decline.object_has_rules_abilities(inherited.id));
    act(&mut decline, target(victim));
    complete(&mut decline);
    settle(&mut decline);
    assert_eq!(decline.object_view(victim).damage, 2);
    assert!(decline.on_battlefield(first.id));
    assert!(!decline.on_battlefield(inherited.id));
    let mut g = branch(g, target(victim));
    complete(&mut g);
    for removed in [false, true] {
        let mut invalid = g.clone();
        if removed {
            invalid.move_object(first.id, Zone::Exile);
        } else {
            invalid.apply_temporary_copy(
                first.reference,
                CopyRecipe::new(Card::Forest),
                CopyDeadline::EndOfTurn,
            );
        }
        settle(&mut invalid);
        assert_eq!(invalid.object_view(victim).damage, 0);
    }
    let mut friendly = g.clone();
    friendly.record_control(friendly.object_ref(victim), p, None);
    settle(&mut friendly);
    assert_eq!(friendly.object_view(victim).damage, 0);
    assert_eq!(friendly.object_view(first.id).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(victim).damage, 2);
    assert!(!g.on_battlefield(first.id));
}

#[test]
fn illuna_copies_an_aura_with_a_new_attachment_or_a_land_without_fighting() {
    let p = Player::P1;
    let mut g = scenario(p);
    let first = field(&mut g, p, "Maned Serval");
    let second = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Island", Zone::Battlefield);
    let aura = hand(&mut g, p, "Solid Footing");
    cast(&mut g, aura, Some(Target::Card(first)));
    settle(&mut g);
    let mut land_copy = g.clone();
    illuna(&mut land_copy, p, land, ENHANCED);
    settle(&mut land_copy);
    let lands = tokens(&land_copy, p);
    assert_eq!(lands.len(), 1);
    assert_eq!(lands[0].name, "Island");
    assert!(lands[0].copied_triggers.is_some());
    act(&mut land_copy, Action::TapMana { card: lands[0].id });
    assert_eq!(land_copy.state.players[p.index()].mana, [0, 1, 0, 0, 0, 0]);
    illuna(&mut g, p, aura, ENHANCED);
    let object = g.object_ref(land);
    reject(&mut g, Action::ChooseAuraAttachment { object });
    let object = g.object_ref(second);
    let mut g = branch(g, Action::ChooseAuraAttachment { object });
    settle(&mut g);
    let copies = tokens(&g, p);
    assert_eq!(copies.len(), 1);
    assert!(copies[0].copied_triggers.is_some());
    assert_eq!(copies[0].attached_to, Some(object));
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(first)));
    assert_eq!(stats(&g, first), (2, 5));
    assert_eq!(stats(&g, second), (3, 3));
}

#[test]
fn illuna_retains_the_merged_abilities_but_not_prior_mutations_or_counters() {
    let p = Player::P0;
    let mut g = scenario(p);
    let host = field(&mut g, p, "Maned Serval");
    merge(&mut g, host, "Vulpikeet", white(2), true);
    settle(&mut g);
    assert_eq!(stats(&g, host), (3, 4));
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    illuna(&mut g, p, host, ENHANCED);
    let copies = tokens(&g, p);
    assert_eq!(copies.len(), 1);
    let copy = &copies[0];
    assert_eq!(copy.name, "Vulpikeet");
    assert_eq!(stats(&g, copy.id), (2, 3));
    assert!(
        copy.keywords
            .contains(Keywords::VIGILANCE.union(Keywords::FLYING))
    );
    assert_eq!(g.mutation_count(copy.reference), 0);
    act(&mut g, target(foe));
    complete(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
    assert_eq!(g.object_view(copy.id).damage, 2);
    merge(&mut g, copy.id, "Sea-Dasher Octopus", blue(1), false);
    settle(&mut g);
    assert_eq!(g.counter_count(copy.id, CounterKind::PlusOne), 1);
    assert_eq!(g.mutation_count(copy.reference), 1);
}

#[test]
fn a_spell_copy_of_illuna_has_no_mana_spent_and_a_stale_target_creates_nothing() {
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let engine = put(&mut g, p, "Lithoform Engine", Zone::Battlefield);
    let spell = hand(&mut g, p, "Mythos of Illuna");
    g.state.players[p.index()].mana = ENHANCED;
    cast(&mut g, spell, Some(Target::Card(host)));
    let mut invalid = g.clone();
    invalid.move_object(host, Zone::Exile);
    invalid.move_object(host, Zone::Battlefield);
    settle(&mut invalid);
    assert!(tokens(&invalid, p).is_empty());
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    copy_spell(&mut g, engine, spell);
    act(&mut g, Action::FinishStackTargets);
    pass_pair(&mut g);
    let copies = tokens(&g, p);
    assert_eq!(copies.len(), 1);
    assert!(copies[0].copied_triggers.is_none());
    pass_pair(&mut g);
    act(&mut g, Action::FinishTargets);
    settle(&mut g);
    let copies = tokens(&g, p);
    assert_eq!(copies.len(), 2);
    assert_eq!(
        copies
            .iter()
            .filter(|copy| copy.copied_triggers.is_some())
            .count(),
        1
    );
}
