use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn declare(game: &mut Game, card: CardId) {
    game.begin_step(Step::BeginCombat);
    passes(game);
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

fn tokens(game: &Game, player: Player, factory: u16) -> Vec<CardId> {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).card == Card::from_catalogue_id(factory))
        .collect()
}

fn check_angel(game: &Game, player: Player) -> CardId {
    let angels = tokens(game, player, 5569);
    assert_eq!(angels.len(), 1);
    let angel = game.object_view(angels[0]);
    assert_eq!((angel.power, angel.toughness, angel.colors), (4, 4, 1));
    assert!(angel.has_subtype("Angel") && !angel.has_subtype("Warrior"));
    assert!(
        angel
            .keywords
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    angels[0]
}

fn both(game: &mut Game, action: Action) {
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|offered| *offered == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
}

#[test]
fn harbinger_counts_four_gross_life_on_either_players_end_step() {
    let owner = Player::P1;
    for (active, amount) in [(owner, 3), (owner, 4), (owner.other(), 4)] {
        let mut game = scenario(active);
        let source = put(&mut game, owner, "Valkyrie Harbinger", Zone::Battlefield);
        assert!(
            game.object_view(source)
                .keywords
                .contains(Keywords::FLYING.union(Keywords::LIFELINK))
        );
        game.gain_life(owner, amount);
        game.lose_life(owner, 5);
        game.begin_step(Step::End);
        game.prepare_triggers();
        settle(&mut game);
        if amount == 4 {
            check_angel(&game, owner);
        } else {
            assert!(tokens(&game, owner, 5569).is_empty());
        }
    }
}

#[test]
fn canopy_boons_only_other_friendly_elves_and_funds_an_ambush_counting_changelings() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Canopy Tactician", Zone::Battlefield);
    let mascot = put(&mut game, p, "Three Tree Mascot", Zone::Battlefield);
    let foreign = put(&mut game, p.other(), "Llanowar Elves", Zone::Battlefield);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&game, source), (3, 3));
    assert_eq!(stats(&game, mascot), (3, 2));
    assert_eq!(stats(&game, foreign), (1, 1));
    assert_eq!(stats(&game, bear), (2, 2));
    let ambush = put(&mut game, p, "Elven Ambush", Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, production, .. } if *card == source && *production == [0, 0, 0, 0, 3, 0]),
    );
    assert!(game.object_view(source).tapped);
    assert_eq!(game.state.players[p.index()].mana, [0, 0, 0, 0, 3, 1]);
    cast(&mut game, ambush, None);
    settle(&mut game);
    let result = tokens(&game, p, 5310);
    assert_eq!(result.len(), 2);
    for id in result {
        let token = game.object_view(id);
        assert!(token.has_subtype("Elf") && token.has_subtype("Warrior"));
        assert_eq!((token.power, token.toughness, token.colors), (2, 2, 16));
    }
}

#[test]
fn cleaving_reaper_spends_three_life_after_a_qualifying_friendly_entrant_has_left() {
    let p = Player::P0;
    for name in ["Serra Angel", "Fearless Liberator"] {
        let mut game = scenario(p);
        let reaper = put(&mut game, p, "Cleaving Reaper", Zone::Graveyard);
        assert!(
            game.object_view(reaper)
                .keywords
                .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
        );
        let foreign = put(&mut game, p.other(), name, Zone::Hand);
        game.move_object(foreign, Zone::Battlefield);
        reject(&mut game, activate(reaper, 0));
        let entrant = put(&mut game, p, name, Zone::Hand);
        cast(&mut game, entrant, None);
        settle(&mut game);
        game.move_object(entrant, Zone::Exile);
        let mut poor = game.clone();
        poor.state.players[p.index()].life = 2;
        reject(&mut poor, activate(reaper, 0));
        act(&mut game, activate(reaper, 0));
        pay_if_needed(&mut game);
        assert_eq!(game.state.players[p.index()].life, 17);
        assert_eq!(game.object_view(reaper).zone, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.object_view(reaper).zone, Zone::Hand);
    }
}

#[test]
fn aspirant_removes_two_generic_from_an_angel_and_reaper_gains_once_for_its_four_milled_cards() {
    let p = Player::P1;
    for hit in [false, true] {
        let mut game = scenario(p);
        let old = put(&mut game, p, "Serra Angel", Zone::Graveyard);
        let mut top = Vec::new();
        for name in [
            "Plains",
            if hit { "Serra Angel" } else { "Island" },
            "Swamp",
            if hit { "Three Tree Mascot" } else { "Mountain" },
        ] {
            top.push(put(&mut game, p, name, Zone::Library));
        }
        let reaper = put(&mut game, p, "Renegade Reaper", Zone::Hand);
        game.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
        reject(&mut game, Action::AnnounceCast { card: reaper });
        put(&mut game, p, "Starnheim Aspirant", Zone::Battlefield);
        let nonangel = put(&mut game, p, "Phyrexian Rager", Zone::Hand);
        reject(&mut game, Action::AnnounceCast { card: nonangel });
        act(&mut game, Action::AnnounceCast { card: reaper });
        act(
            &mut game,
            Action::PayCosts {
                payment: [0, 0, 1, 0, 0, 0],
            },
        );
        settle(&mut game);
        assert!(game.object_view(reaper).keywords.contains(Keywords::FLYING));
        assert_eq!(
            game.state.players[p.index()].life,
            if hit { 24 } else { 20 }
        );
        for id in top.into_iter().chain([old]) {
            assert_eq!(game.object_view(id).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn skald_rechecks_its_equipment_after_tapping_to_attack() {
    let p = Player::P1;
    let mut game = scenario(p);
    let skald = put(&mut game, p, "Warchanter Skald", Zone::Battlefield);
    let gear = put(&mut game, p, "Goldvein Pick", Zone::Battlefield);
    let mut bare = game.clone();
    declare(&mut bare, skald);
    assert!(bare.state.stack.is_empty());
    act(&mut game, activate(gear, 0));
    target(&mut game, skald);
    pay_if_needed(&mut game);
    settle(&mut game);
    declare(&mut game, skald);
    let mut lost = game.clone();
    lost.move_object(gear, Zone::Hand);
    settle(&mut lost);
    assert!(tokens(&lost, p, 9300).is_empty());
    settle(&mut game);
    let dwarves = tokens(&game, p, 9300);
    assert_eq!(dwarves.len(), 1);
    let token = game.object_view(dwarves[0]);
    assert!(token.has_subtype("Dwarf") && token.has_subtype("Berserker"));
    assert_eq!((token.power, token.toughness, token.colors), (2, 1, 8));
}

#[test]
fn rampage_makes_a_vigilant_angel_and_its_token_death_makes_the_opponent_choose() {
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let ench = put(&mut game, p, "Rampage of the Valkyries", Zone::Hand);
    let bear = put(&mut game, q, "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut game, q, "Hill Giant", Zone::Battlefield);
    cast(&mut game, ench, None);
    settle(&mut game);
    let angel = check_angel(&game, p);
    let removal = put(&mut game, p, "Murder", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(angel)));
    passes(&mut game);
    passes(&mut game);
    assert_eq!(game.actor(), Some(q));
    for chosen in [bear, giant] {
        let mut branch = game.clone();
        let object = branch.object_ref(chosen);
        act(&mut branch, Action::Sacrifice { object });
        settle(&mut branch);
        assert_eq!(branch.object_view(chosen).zone, Zone::Graveyard);
        assert_eq!(
            branch
                .object_view(if chosen == bear { giant } else { bear })
                .zone,
            Zone::Battlefield
        );
    }
}

#[test]
fn elementalist_reveals_another_giant_or_pays_two_then_offers_only_a_hand_spell_on_attack() {
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let source = put(&mut game, p, "Surtland Elementalist", Zone::Hand);
    let divination = put(&mut game, p, "Divination", Zone::Hand);
    let base = [0, 2, 0, 0, 0, 5];
    game.state.players[p.index()].mana = base;
    reject(&mut game, Action::AnnounceCast { card: source });
    let mut cash = game.clone();
    let total = [0, 2, 0, 0, 0, 7];
    cash.state.players[p.index()].mana = total;
    act(&mut cash, Action::AnnounceCast { card: source });
    act(&mut cash, Action::ChooseCastBehold { pay: false });
    act(&mut cash, Action::PayCosts { payment: total });
    assert!(cash.observe(q).known_hand.is_empty());
    settle(&mut cash);
    assert_eq!(stats(&cash, source), (8, 8));

    let giant = put(&mut game, p, "Hill Giant", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: source });
    act(&mut game, Action::ChooseCastBehold { pay: true });
    pay(&mut game);
    choose(&mut game, |action| {
        matches!(action, Action::ChooseCastCost { .. })
    });
    let exact = game.object_ref(giant);
    assert_eq!(game.observe(p).behold_cost.unwrap().candidates, [exact]);
    assert!(game.observe(q).behold_cost.is_none());
    both(&mut game, Action::ChooseBeholdCost { object: exact });
    assert_eq!(game.observe(q).known_hand, [exact]);
    settle(&mut game);
    game.state.objects[source as usize].summoning_sick = false;
    declare(&mut game, source);
    passes(&mut game);
    let cast_giant = Action::CastFreeDuringResolution {
        object: game.object_ref(giant),
        face: CastFace::Normal,
    };
    reject(&mut game, cast_giant);
    assert!(game.observe(q).resolution_free_casts.is_none());
    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    assert_eq!(decline.object_view(divination).zone, Zone::Hand);
    let spell = game.object_ref(divination);
    act(
        &mut game,
        Action::CastFreeDuringResolution {
            object: spell,
            face: CastFace::Normal,
        },
    );
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (cast.origin, cast.method, cast.payment),
        (Zone::Hand, CastMethod::Free, [0; 6])
    );
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
}

#[test]
fn flinger_targets_only_after_an_actual_sacrifice_and_doubles_a_giants_last_power() {
    let p = Player::P1;
    let mut game = scenario(p);
    let flinger = put(&mut game, p, "Surtland Flinger", Zone::Battlefield);
    let cub = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    game.add_counter(giant, CounterKind::PlusOne, 1);
    declare(&mut game, flinger);
    passes(&mut game);
    let illegal = game.object_ref(flinger);
    reject(&mut game, Action::Sacrifice { object: illegal });
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    assert!(declined.state.stack.is_empty());
    for (id, damage) in [(cub, 2), (giant, 8)] {
        let mut branch = game.clone();
        let object = branch.object_ref(id);
        act(&mut branch, Action::Sacrifice { object });
        assert_eq!(branch.object_view(id).zone, Zone::Graveyard);
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        branch.move_object(flinger, Zone::Graveyard);
        settle(&mut branch);
        assert_eq!(branch.state.players[p.other().index()].life, 20 - damage);
    }
}

#[test]
fn armed_and_armored_animates_current_vehicles_and_attaches_only_the_chosen_equipment() {
    let p = Player::P0;
    let mut game = scenario(p);
    let dwarf = put(&mut game, p, "Fearless Liberator", Zone::Battlefield);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(
        &mut game,
        p.other(),
        "Fearless Liberator",
        Zone::Battlefield,
    );
    let car = put(&mut game, p, "Funeral Longboat", Zone::Battlefield);
    let foreign_car = put(&mut game, p.other(), "Funeral Longboat", Zone::Battlefield);
    let pick = put(&mut game, p, "Goldvein Pick", Zone::Battlefield);
    let loose = put(&mut game, p, "Kor Halberd", Zone::Battlefield);
    let spell = put(&mut game, p, "Armed and Armored", Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    assert!(game.is_creature(car) && !game.is_creature(foreign_car));
    assert_eq!(stats(&game, car), (3, 3));
    for id in [foreign, bear] {
        let recipient = game.object_ref(id);
        reject(&mut game, Action::ChooseEquipmentRecipient { recipient });
    }
    let recipient = game.object_ref(dwarf);
    act(&mut game, Action::ChooseEquipmentRecipient { recipient });
    let mut none = game.clone();
    act(
        &mut none,
        Action::ChooseEquipmentAttachment { equipment: None },
    );
    assert!(none.object_view(pick).attached_to.is_none());
    let equipment = Some(game.object_ref(pick));
    act(&mut game, Action::ChooseEquipmentAttachment { equipment });
    act(
        &mut game,
        Action::ChooseEquipmentAttachment { equipment: None },
    );
    settle(&mut game);
    assert_eq!(game.object_view(pick).attached_to, Some(recipient));
    assert!(game.object_view(loose).attached_to.is_none());
    game.finish_cleanup();
    assert!(!game.is_creature(car));
    assert_eq!(game.object_view(pick).attached_to, Some(recipient));
}

#[test]
fn elderfang_ritualist_cannot_return_itself_but_can_return_another_copy_or_a_changeling() {
    for name in ["Elderfang Ritualist", "Morcant's Loyalist"] {
        let p = Player::P0;
        let mut game = scenario(p);
        let source = put(&mut game, p, name, Zone::Battlefield);
        let other = put(&mut game, p, name, Zone::Graveyard);
        let changeling = put(&mut game, p, "Nameless Inversion", Zone::Graveyard);
        let bear = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
        let foreign = put(&mut game, p.other(), "Llanowar Elves", Zone::Graveyard);
        let removal = put(&mut game, p, "Murder", Zone::Hand);
        cast(&mut game, removal, Some(Target::Card(source)));
        passes(&mut game);
        for id in [source, bear, foreign] {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
        }
        for id in [other, changeling] {
            let mut branch = game.clone();
            target(&mut branch, id);
            settle(&mut branch);
            assert_eq!(branch.object_view(id).zone, Zone::Hand);
            assert_eq!(branch.object_view(source).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn thornmantle_allocates_counter_kinds_or_weakens_an_opponent_using_the_live_elf_count() {
    let p = Player::P0;
    let mut game = scenario(p);
    let elf = put(&mut game, p, "Llanowar Elves", Zone::Battlefield);
    put(&mut game, p.other(), "Llanowar Elves", Zone::Battlefield);
    let bear = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let gear = put(&mut game, p, "Short Bow", Zone::Battlefield);
    game.add_counter(gear, CounterKind::Charge, 1);
    game.add_counter(gear, CounterKind::PlusOne, 2);
    let source = put(&mut game, p, "Thornmantle Striker", Zone::Hand);
    cast(&mut game, source, None);
    passes(&mut game);
    let mut weaken = game.clone();
    act(&mut weaken, Action::ChooseMode { mode: 1 });
    reject(
        &mut weaken,
        Action::ChooseTarget {
            target: Target::Card(elf),
        },
    );
    target(&mut weaken, bear);
    weaken.move_object(elf, Zone::Exile);
    settle(&mut weaken);
    assert_eq!(stats(&weaken, bear), (2, 2));
    weaken.finish_cleanup();
    assert_eq!(stats(&weaken, bear), (3, 3));

    act(&mut game, Action::ChooseMode { mode: 0 });
    target(&mut game, gear);
    passes(&mut game);
    let allocation = game.counter_removal_domain().unwrap();
    assert_eq!((allocation.minimum, allocation.maximum), (2, Some(2)));
    let mut selected = Counters::of(CounterKind::PlusOne, 1);
    selected.add(CounterKind::Charge, 1);
    act(
        &mut game,
        Action::ChooseCounterRemoval { counters: selected },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(gear, CounterKind::Charge), 0);
    assert_eq!(game.counter_count(gear, CounterKind::PlusOne), 1);
}

#[test]
fn bearded_axe_counts_itself_and_an_equipment_vehicle_once_as_the_board_changes() {
    let p = Player::P1;
    let mut game = scenario(p);
    let axe = put(&mut game, p, "Bearded Axe", Zone::Battlefield);
    let host = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let dwarf = put(&mut game, p, "Fearless Liberator", Zone::Battlefield);
    let both_types = put(&mut game, p, "Rover Blades", Zone::Battlefield);
    put(&mut game, p.other(), "Funeral Longboat", Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut game, activate(axe, 0));
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut game, activate(axe, 0));
    target(&mut game, host);
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, host), (5, 5));
    game.move_object(both_types, Zone::Hand);
    assert_eq!(stats(&game, host), (4, 4));
    game.change_controller(game.object_ref(dwarf), p.other());
    assert_eq!(stats(&game, host), (3, 3));
    game.move_object(axe, Zone::Graveyard);
    assert_eq!(stats(&game, host), (2, 2));
}

#[test]
fn fire_giants_fury_exiles_the_actual_combat_damage_for_normal_play_through_the_next_turn() {
    let p = Player::P0;
    let mut game = scenario(p);
    let giant = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let foreign = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, p, "Fire Giant's Fury", Zone::Hand);
    let known: Vec<_> = ["Plains", "Island", "Swamp", "Mountain", "Grizzly Bears"]
        .into_iter()
        .map(|name| put(&mut game, p, name, Zone::Library))
        .collect();
    act(&mut game, Action::AnnounceCast { card: spell });
    for wrong in [foreign, bear] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
    }
    target(&mut game, giant);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, giant), (5, 5));
    assert!(game.object_view(giant).keywords.contains(Keywords::TRAMPLE));
    declare(&mut game, giant);
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    for _ in 0..12 {
        if game.object_view(known[0]).zone == Zone::Exile {
            break;
        }
        if let Some(assignment) = game.damage_assignment_range() {
            act(
                &mut game,
                Action::AssignDamage {
                    target: assignment.target,
                    amount: assignment.maximum,
                },
            );
        } else {
            act(&mut game, Action::Pass);
        }
    }
    assert_eq!(game.state.players[p.other().index()].life, 15);
    let permissions = game.observe(p).exile_permissions;
    assert_eq!(permissions.len(), 5);
    for card in &known {
        let exact = game.object_ref(*card);
        assert_eq!(game.object_view(*card).zone, Zone::Exile);
        assert!(permissions.iter().any(|grant| grant.object == exact
            && grant.player == p
            && grant.expiry == ExilePlayExpiry::EndOfNextTurn
            && !grant.cast_only));
    }
    game.begin_step(Step::Main2);
    let creature = *known.last().unwrap();
    game.state.players[p.index()].mana = [0; 6];
    reject(&mut game, Action::AnnounceExile { card: creature });
    act(&mut game, Action::PlayLand { card: known[0] });
    reject(&mut game, Action::PlayLand { card: known[1] });
    game.finish_cleanup();
    assert_eq!(stats(&game, giant), (3, 3));
    assert!(!game.object_view(giant).keywords.contains(Keywords::TRAMPLE));
}

#[test]
fn the_assault_cart_needs_two_power_to_crew_and_two_distinct_friendly_treasures_to_return() {
    let p = Player::P1;
    let mut game = scenario(p);
    let cart = put(&mut game, p, "Gilded Assault Cart", Zone::Battlefield);
    let [a, b] = [(); 2].map(|_| put(&mut game, p, "Llanowar Elves", Zone::Battlefield));
    act(&mut game, activate(cart, 0));
    let first = game.object_ref(a);
    act(&mut game, Action::ChooseCrewer { object: first });
    reject(&mut game, Action::FinishCrew);
    let second = game.object_ref(b);
    act(&mut game, Action::ChooseCrewer { object: second });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert_eq!(stats(&game, cart), (5, 1));
    assert!(game.object_view(cart).keywords.contains(Keywords::TRAMPLE));
    game.move_object(cart, Zone::Graveyard);
    game.create_tokens(p, Card::from_catalogue_id(5302), 1, false);
    game.create_tokens(p.other(), Card::from_catalogue_id(5302), 1, false);
    reject(&mut game, activate(cart, 1));
    game.create_tokens(p, Card::from_catalogue_id(5302), 1, false);
    let treasury = tokens(&game, p, 5302);
    let foreign = game.object_ref(tokens(&game, p.other(), 5302)[0]);
    act(&mut game, activate(cart, 1));
    reject(&mut game, Action::ChooseAdditionalCost { object: foreign });
    let first = game.object_ref(treasury[0]);
    let second = game.object_ref(treasury[1]);
    act(&mut game, Action::ChooseAdditionalCost { object: first });
    reject(&mut game, Action::ChooseAdditionalCost { object: first });
    both(&mut game, Action::ChooseAdditionalCost { object: second });
    pay_if_needed(&mut game);
    assert!(tokens(&game, p, 5302).is_empty());
    assert_eq!(game.object_view(cart).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(cart).zone, Zone::Hand);
}

#[test]
fn giants_grasp_can_enchant_a_kindred_giant_and_keeps_control_only_while_the_aura_remains() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let grasp = put(&mut game, p, "Giant's Grasp", Zone::Hand);
    let giant = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut game, q, "Hill Giant", Zone::Battlefield);
    let land = put(&mut game, q, "Mountain", Zone::Battlefield);
    let prize = put(&mut game, q, "Hedron Archive", Zone::Battlefield);
    let remove = put(&mut game, p, "Disenchant", Zone::Hand);
    let host = game.object_ref(giant);
    let kindred = CopyRecipe {
        overrides: Some(CopyOverrides {
            kinds: Some(16 | 128),
            ..CopyOverrides::NONE
        }),
        ..CopyRecipe::new(Card::HillGiant)
    };
    game.apply_temporary_copy(host, kindred, CopyDeadline::EndOfTurn);
    assert!(!game.is_creature(giant) && game.has_subtype(giant, "Giant"));
    act(&mut game, Action::AnnounceCast { card: grasp });
    for wrong in [foreign, bear] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
    }
    both(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(giant),
        },
    );
    pay(&mut game);
    passes(&mut game);
    assert_eq!(game.object_view(grasp).attached_to, Some(host));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    assert!(game.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(bear)
    }));
    both(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(prize),
        },
    );
    let mut removed_early = game.clone();
    cast(&mut removed_early, remove, Some(Target::Card(grasp)));
    settle(&mut removed_early);
    assert_eq!(removed_early.object_view(grasp).zone, Zone::Graveyard);
    assert_eq!(removed_early.object_view(prize).controller, q);

    settle(&mut game);
    assert_eq!(game.object_view(prize).controller, p);
    let mut host_stolen = game.clone();
    host_stolen.record_fixed_control_batch([(host, q)]);
    host_stolen.state_based_actions();
    assert_eq!(host_stolen.object_view(grasp).zone, Zone::Graveyard);
    assert_eq!(host_stolen.object_view(prize).controller, q);

    let aura = game.object_ref(grasp);
    game.record_fixed_control_batch([(host, q), (aura, q)]);
    game.state_based_actions();
    assert_eq!(game.object_view(grasp).attached_to, Some(host));
    assert_eq!(game.object_view(grasp).controller, q);
    assert_eq!(game.object_view(prize).controller, p);
    cast(&mut game, remove, Some(Target::Card(grasp)));
    settle(&mut game);
    assert_eq!(game.object_view(prize).controller, q);
}

#[test]
fn ritualist_draws_for_a_friendly_entry_copy_with_its_name_even_if_the_copy_leaves() {
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let first = put(&mut game, p, "Gladewalker Ritualist", Zone::Hand);
    assert!(game.has_subtype(first, "Elf") && game.has_subtype(first, "Giant"));
    cast(&mut game, first, None);
    settle(&mut game);
    assert_eq!(stats(&game, first), (3, 3));
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 0);

    let enemy = put(&mut game, q, "Gladewalker Ritualist", Zone::Battlefield);
    let blink = put(&mut game, p, "Planar Incision", Zone::Hand);
    cast(&mut game, blink, Some(Target::Card(enemy)));
    settle(&mut game);
    let mascot = put(&mut game, p, "Three Tree Mascot", Zone::Hand);
    cast(&mut game, mascot, None);
    settle(&mut game);
    for player in [p, q] {
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    }

    let entrant = put(&mut game, p, "Undercover Operative", Zone::Hand);
    cast(&mut game, entrant, None);
    passes(&mut game);
    let mut other_name = game.clone();
    let object = Some(other_name.object_ref(mascot));
    act(&mut other_name, Action::ChooseEntryCopy { object });
    settle(&mut other_name);
    assert!(other_name.has_subtype(entrant, "Shapeshifter"));
    assert_eq!(other_name.object_view(entrant).name(), "Three Tree Mascot");
    assert_eq!(other_name.state.players[p.index()].cards_drawn_this_turn, 0);

    let object = Some(game.object_ref(enemy));
    both(&mut game, Action::ChooseEntryCopy { object });
    assert_eq!(game.object_view(entrant).name(), "Gladewalker Ritualist");
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(
        game.state.stack[0].source.unwrap().object,
        game.object_ref(first)
    );
    let bounce = put(&mut game, p, "Unsummon", Zone::Hand);
    cast(&mut game, bounce, Some(Target::Card(entrant)));
    settle(&mut game);
    assert_eq!(game.object_view(entrant).name(), "Undercover Operative");
    assert_eq!(game.object_view(entrant).zone, Zone::Hand);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[q.index()].cards_drawn_this_turn, 0);
}

#[test]
fn two_ritualists_returned_together_by_haunting_voyage_draw_for_each_other() {
    let p = Player::P1;
    let mut game = scenario(p);
    let pair = [(); 2].map(|_| put(&mut game, p, "Gladewalker Ritualist", Zone::Graveyard));
    let voyage = put(&mut game, p, "Haunting Voyage", Zone::Hand);
    cast(&mut game, voyage, None);
    passes(&mut game);
    act(
        &mut game,
        Action::ChooseCreatureType {
            creature_type: CreatureType::from_name("Elf").unwrap(),
        },
    );
    for id in pair {
        let object = game.object_ref(id);
        both(&mut game, Action::SelectGraveyardReturn { object });
    }
    assert_eq!(game.state.ordering_triggers.len(), 2);
    for id in pair {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
        assert!(game.state.ordering_triggers.iter().any(|item| {
            item.source
                .is_some_and(|source| source.object == game.object_ref(id))
        }));
    }
    choose(&mut game, |action| {
        matches!(action, Action::PutTrigger { .. })
    });
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
}

#[test]
fn absorb_identity_on_an_opponents_turn_copies_the_operatives_angel_without_its_growth_or_shield() {
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(q);
    let angel = put(&mut game, q, "Serra Angel", Zone::Battlefield);
    let operative = put(&mut game, q, "Undercover Operative", Zone::Hand);
    let ritualist = put(&mut game, p, "Gladewalker Ritualist", Zone::Battlefield);
    let mascot = put(&mut game, p, "Three Tree Mascot", Zone::Battlefield);
    let rival = put(&mut game, q, "Three Tree Mascot", Zone::Battlefield);
    game.add_counter(ritualist, CounterKind::PlusOne, 1);
    cast(&mut game, operative, None);
    passes(&mut game);
    let object = Some(game.object_ref(angel));
    act(&mut game, Action::ChooseEntryCopy { object });
    settle(&mut game);
    let growth = put(&mut game, q, "Giant Growth", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(operative)));
    settle(&mut game);
    assert_eq!(stats(&game, operative), (7, 7));
    assert_eq!(game.counter_count(operative, CounterKind::Shield), 1);

    let absorb = put(&mut game, p, "Absorb Identity", Zone::Hand);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(p));
    game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    cast(&mut game, absorb, Some(Target::Card(operative)));
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    passes(&mut game);
    assert_eq!(game.actor(), Some(p));
    assert_eq!(game.object_view(operative).zone, Zone::Hand);
    assert_eq!(game.object_view(operative).name(), "Undercover Operative");
    let mut decline = game.clone();
    both(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(
        decline.object_view(ritualist).name(),
        "Gladewalker Ritualist"
    );
    assert_eq!(decline.object_view(mascot).name(), "Three Tree Mascot");
    assert_eq!(decline.object_view(operative).zone, Zone::Hand);

    both(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    for id in [ritualist, mascot] {
        let view = game.object_view(id);
        assert_eq!(view.name(), "Serra Angel");
        assert!(
            view.keywords
                .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
        );
        assert_eq!(game.counter_count(id, CounterKind::Shield), 0);
    }
    assert_eq!(stats(&game, ritualist), (5, 5));
    assert_eq!(stats(&game, mascot), (4, 4));
    assert_eq!(game.object_view(rival).name(), "Three Tree Mascot");
    game.begin_step(Step::End);
    assert_eq!(game.object_view(mascot).name(), "Serra Angel");
    game.finish_cleanup();
    assert_eq!(game.object_view(ritualist).name(), "Gladewalker Ritualist");
    assert_eq!(game.object_view(mascot).name(), "Three Tree Mascot");
    assert_eq!(stats(&game, ritualist), (4, 4));
}

#[test]
fn returning_your_ritualist_copies_it_onto_the_remaining_shapeshifter_and_blinking_it_stops_the_spell()
 {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let ritualist = put(&mut game, p, "Gladewalker Ritualist", Zone::Battlefield);
    let mascot = put(&mut game, p, "Three Tree Mascot", Zone::Battlefield);
    let absorb = put(&mut game, p, "Absorb Identity", Zone::Hand);
    let old = game.object_ref(ritualist);
    cast(&mut game, absorb, Some(Target::Card(ritualist)));
    let mut blinked = game.clone();
    let blink = put(&mut blinked, q, "Planar Incision", Zone::Hand);
    act(&mut blinked, Action::Pass);
    cast(&mut blinked, blink, Some(Target::Card(ritualist)));
    settle(&mut blinked);
    assert_ne!(blinked.object_ref(ritualist), old);
    assert_eq!(blinked.object_view(ritualist).zone, Zone::Battlefield);
    assert_eq!(blinked.object_view(mascot).name(), "Three Tree Mascot");
    assert_eq!(blinked.object_view(absorb).zone, Zone::Graveyard);
    assert_eq!(blinked.state.players[p.index()].cards_drawn_this_turn, 0);

    passes(&mut game);
    assert_eq!(game.object_view(ritualist).zone, Zone::Hand);
    both(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(mascot).name(), "Gladewalker Ritualist");
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 0);
    cast(&mut game, ritualist, None);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    game.finish_cleanup();
    assert_eq!(game.object_view(mascot).name(), "Three Tree Mascot");
    assert_eq!(game.object_view(ritualist).name(), "Gladewalker Ritualist");
}
