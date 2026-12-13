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
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Elderfang Ritualist", Zone::Battlefield);
    let other = put(&mut game, p, "Elderfang Ritualist", Zone::Graveyard);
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
