//! Aftermath scenarios for the multicolored cards covered by this batch.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn wait_until(game: &mut Game, reached: impl Fn(&Game) -> bool) {
    for _ in 0..40 {
        if reached(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::PutTrigger { .. } | Action::FinishBlockers
            )
        });
    }
    panic!("scenario did not reach its next decision");
}

fn resolve(game: &mut Game) {
    wait_until(game, |game| {
        game.state.pending == Pending::Priority
            && game.state.stack.is_empty()
            && game.state.resolving.is_none()
    });
}

fn declare(game: &mut Game, cards: &[CardId]) {
    wait_until(game, |game| game.state.pending == Pending::Attackers);
    for &card in cards {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn select(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}

fn cast_offered_copy(game: &Game, copy: ObjectRef) -> Action {
    assert!(
        game.state
            .resolution_free_casts
            .as_ref()
            .is_some_and(|offer| offer.remaining.contains(&copy))
    );
    Action::CastExiledDuringResolution {
        object: copy,
        face: CastFace::Normal,
    }
}

#[test]
fn feast_samples_turn_deaths_when_it_resolves_and_distributes_without_targeting() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(
        &mut game,
        player,
        "Feast of the Victorious Dead",
        Zone::Battlefield,
    );
    let first_death = put(&mut game, opponent, "Llanowar Elves", Zone::Battlefield);
    let second_death = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let equipment = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    let response = put(&mut game, player, "Shock", Zone::Hand);

    let mut no_deaths = game.clone();
    no_deaths.begin_step(Step::End);
    no_deaths.prepare_triggers();
    assert!(no_deaths.state.stack.is_empty());

    cast(&mut game, shock, Some(Target::Card(first_death)));
    settle(&mut game);
    assert_eq!(game.object_view(first_death).zone, Zone::Graveyard);
    game.begin_step(Step::End);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    assert!(game.state.stack[0].targets.is_empty());
    cast(&mut game, response, Some(Target::Card(second_death)));
    wait_until(&mut game, |game| {
        game.state.pending == Pending::EffectChoice { player }
    });
    assert_eq!(game.state.players[player.index()].life, 22);
    let decline = Action::ChooseOptional { accept: false };
    let mut zero = game.clone();
    act(&mut zero, decline.clone());
    resolve(&mut zero);
    assert_eq!(zero.state.players[player.index()].life, 22);
    assert_eq!(zero.counter_count(first, CounterKind::PlusOne), 0);
    assert_eq!(zero.counter_count(second, CounterKind::PlusOne), 0);

    let invalid = select(&game, equipment);
    reject(&mut game, invalid);
    let first_choice = select(&game, first);
    act(&mut game, first_choice);
    reject(&mut game, decline);
    let second_choice = select(&game, second);
    act(&mut game, second_choice);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(second, CounterKind::PlusOne), 1);
}

#[test]
fn thopteryx_grants_ward_to_legendary_noncreatures_and_the_ward_survives_its_source() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let bird = put(
        &mut game,
        player,
        "Gold-Forged Thopteryx",
        Zone::Battlefield,
    );
    let legendary = put(&mut game, player, "The Irencrag", Zone::Battlefield);
    let equipment = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let spell = put(&mut game, opponent, "Disenchant", Zone::Hand);
    assert!(
        game.keywords(bird)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    act(&mut game, Action::Pass);

    let mut mundane = game.clone();
    cast(&mut mundane, spell, Some(Target::Card(equipment)));
    assert_eq!(mundane.state.stack.len(), 1);
    cast(&mut game, spell, Some(Target::Card(legendary)));
    assert_eq!(game.state.stack.len(), 2);
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().object,
        game.object_ref(legendary)
    );
    game.move_object(bird, Zone::Graveyard);
    pass_pair(&mut game);
    let request = game.observe(opponent).resolution_payment.unwrap();
    assert_eq!(request.cost.generic, 2);
    act(&mut game, Action::DeclineResolutionMana);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.object_view(legendary).zone, Zone::Battlefield);
}

#[test]
fn jolrael_sizes_the_animating_effect_on_resolution_and_draws_from_land_combat() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(
        &mut game,
        player,
        "Jolrael, Voice of Zhalfir",
        Zone::Battlefield,
    );
    let land = put(&mut game, player, "Forest", Zone::Hand);
    let enemy_land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let response = put(&mut game, player, "Shock", Zone::Hand);
    put(&mut game, player, "Mountain", Zone::Hand);
    put(&mut game, player, "Island", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();

    reject(&mut game, target(enemy_land));
    reject(&mut game, target(creature));
    let mut decline = game.clone();
    act(&mut decline, Action::FinishTargets);
    settle(&mut decline);
    assert_eq!(decline.object_view(land).kinds, 2);

    act(&mut game, target(land));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    cast(&mut game, response, Some(Target::Player(opponent)));
    settle(&mut game);
    let animated = game.object_view(land);
    assert_eq!(animated.kinds, 1 | 2);
    assert_eq!(animated.colors, 2 | 16);
    assert!(animated.has_subtype("Bird") && animated.has_subtype("Forest"));
    assert!(
        animated
            .keywords
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    assert_eq!((animated.power, animated.toughness), (2, 2));
    declare(&mut game, &[land, creature]);
    wait_until(&mut game, |game| game.state.step == Step::EndCombat);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    game.finish_cleanup();
    assert_eq!(game.object_view(land).kinds, 2);
}

#[test]
fn kiora_uses_a_hand_casts_mana_value_and_keeps_the_look_private() {
    let player = Player::P1;
    let mut game = scenario(player);
    let kiora = put(
        &mut game,
        player,
        "Kiora, Sovereign of the Deep",
        Zone::Battlefield,
    );
    let equal = put(&mut game, player, "Gearseeker Serpent", Zone::Library);
    let cheap = put(&mut game, player, "Llanowar Elves", Zone::Library);
    let land = put(&mut game, player, "Mountain", Zone::Library);
    let serpent = put(&mut game, player, "Gearseeker Serpent", Zone::Hand);
    let nonmatching = put(&mut game, player, "Bear Cub", Zone::Hand);
    assert!(game.keywords(kiora).contains(Keywords::VIGILANCE));

    let mut wrong_zone = game.clone();
    wrong_zone.move_object(serpent, Zone::Exile);
    wrong_zone.grant_exile_play_permission(player, wrong_zone.object_ref(serpent), false);
    act(&mut wrong_zone, Action::AnnounceExile { card: serpent });
    pay(&mut wrong_zone);
    assert_eq!(wrong_zone.state.stack.len(), 1);

    cast(&mut game, nonmatching, None);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    cast(&mut game, serpent, None);
    wait_until(&mut game, |game| {
        matches!(game.state.pending, Pending::ResolutionCasts { .. })
    });
    let look = game.observe(player).library_cast_look.unwrap();
    assert_eq!(look.cards.len(), 7);
    assert!(game.observe(player.other()).library_cast_look.is_none());
    let offered = |game: &Game, card| Action::CastExiledDuringResolution {
        object: game.object_ref(card),
        face: CastFace::Normal,
    };
    for ineligible in [equal, land] {
        let action = offered(&game, ineligible);
        reject(&mut game, action);
    }

    let action = offered(&game, cheap);
    act(&mut game, action);
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Free
    );
    settle(&mut game);
    assert_eq!(game.object_view(cheap).zone, Zone::Battlefield);
    assert_eq!(game.object_view(equal).zone, Zone::Library);
    assert_eq!(game.object_view(land).zone, Zone::Library);
}

#[test]
fn nahiri_uses_equipment_affinity_and_grants_each_equipped_dealers_exile_play() {
    let player = Player::P0;
    let mut game = scenario(player);
    let nahiri = put(&mut game, player, "Nahiri, Forged in Fury", Zone::Hand);
    let one = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let two = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let unarmed = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let first = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let second = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let other = put(&mut game, player, "Darksteel Colossus", Zone::Battlefield);
    let ordinary = put(&mut game, player, "Shock", Zone::Library);
    let free = put(&mut game, player, "Short Bow", Zone::Library);
    game.state.objects[first as usize].attached_to = Some(game.object_ref(one));
    game.state.objects[second as usize].attached_to = Some(game.object_ref(two));
    game.state.players[player.index()].mana = [1, 0, 0, 1, 0, 2];
    cast(&mut game, nahiri, None);
    assert_eq!(game.state.stack.last().unwrap().mana_value(), 6);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    settle(&mut game);

    game.begin_step(Step::BeginCombat);
    declare(&mut game, &[one, two, unarmed]);
    resolve(&mut game);
    for card in [ordinary, free] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    assert_eq!(game.object_view(other).zone, Zone::Battlefield);
    game.move_object(nahiri, Zone::Graveyard);
    game.begin_step(Step::Main2);
    let alt = |card| Action::AnnounceExileFree {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    reject(&mut game, alt(ordinary));
    act(&mut game, alt(free));
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(free).zone, Zone::Battlefield);
}

#[test]
fn nahiris_resolve_boosts_creatures_and_returns_selected_cards_to_their_owners() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let enchantment = put(&mut game, player, "Nahiri's Resolve", Zone::Battlefield);
    let owned = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let stolen = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    game.record_control(game.object_ref(stolen), player, None);
    game.state.objects[stolen as usize].summoning_sick = true;
    assert_eq!(stats(&game, stolen), (3, 2));
    assert!(game.keywords(stolen).contains(Keywords::HASTE));
    assert_eq!(stats(&game, other), (2, 2));
    assert!(!game.keywords(other).contains(Keywords::HASTE));

    game.begin_step(Step::End);
    game.prepare_triggers();
    wait_until(&mut game, |game| {
        game.state.pending == Pending::EffectChoice { player }
    });
    for forbidden in [enchantment, other, land] {
        let action = select(&game, forbidden);
        reject(&mut game, action);
    }
    for card in [owned, stolen] {
        let action = select(&game, card);
        act(&mut game, action);
    }
    act(&mut game, Action::FinishEffectChoice);
    resolve(&mut game);
    assert_eq!(game.object_view(owned).zone, Zone::Exile);
    assert_eq!(game.object_view(stolen).zone, Zone::Exile);
    game.move_object(enchantment, Zone::Graveyard);
    game.finish_cleanup();
    assert_eq!(game.state.active, opponent);
    assert_eq!(game.object_view(stolen).zone, Zone::Exile);
    game.finish_cleanup();
    game.prepare_triggers();
    assert_eq!(game.state.active, player);
    resolve(&mut game);
    assert_eq!(game.object_view(owned).zone, Zone::Battlefield);
    assert_eq!(game.object_view(owned).controller, player);
    assert_eq!(game.object_view(stolen).zone, Zone::Battlefield);
    assert_eq!(game.object_view(stolen).controller, opponent);
}

#[test]
fn narset_copies_a_strictly_cheaper_noncreature_and_stacks_each_prowess_instance() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let narset = put(
        &mut game,
        player,
        "Narset, Enlightened Exile",
        Zone::Battlefield,
    );
    let ally = put(
        &mut game,
        player,
        "Kitsa, Otterball Elite",
        Zone::Battlefield,
    );
    let valid = put(&mut game, opponent, "Lightning Helix", Zone::Graveyard);
    let equal = put(&mut game, player, "Divination", Zone::Graveyard);
    let creature = put(&mut game, player, "Llanowar Elves", Zone::Graveyard);
    let land = put(&mut game, opponent, "Mountain", Zone::Graveyard);
    game.begin_step(Step::BeginCombat);
    declare(&mut game, &[narset]);
    for invalid in [equal, creature, land] {
        reject(&mut game, target(invalid));
    }
    act(&mut game, target(valid));
    wait_until(&mut game, |game| {
        game.state.pending == Pending::ResolutionCasts { player }
    });
    assert_eq!(game.object_view(valid).zone, Zone::Exile);
    let copy = game
        .observe(player)
        .resolution_free_casts
        .unwrap()
        .remaining[0];
    let cast = cast_offered_copy(&game, copy);
    act(&mut game, cast);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    resolve(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 17);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert_eq!(stats(&game, narset), (4, 5));
    assert_eq!(stats(&game, ally), (3, 5));
}

#[test]
fn nashi_accepts_a_rat_or_legendary_card_and_the_paid_copy_becomes_a_token() {
    let player = Player::P1;
    let mut game = scenario(player);
    let nashi = put(&mut game, player, "Nashi, Moon's Legacy", Zone::Battlefield);
    let legendary = put(&mut game, player, "The Irencrag", Zone::Graveyard);
    let rat = put(&mut game, player, "Nezumi Linkbreaker", Zone::Graveyard);
    let ordinary = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let foreign = put(&mut game, player.other(), "The Irencrag", Zone::Graveyard);
    let swamp = put(&mut game, player, "Swamp", Zone::Battlefield);
    assert!(game.keywords(nashi).contains(Keywords::MENACE));
    game.begin_step(Step::BeginCombat);
    declare(&mut game, &[nashi]);
    assert!(game.legal_actions().contains(&target(legendary)));
    assert!(game.legal_actions().contains(&target(rat)));
    for invalid in [ordinary, foreign] {
        reject(&mut game, target(invalid));
    }
    let mut declined = game.clone();
    act(&mut declined, Action::FinishTargets);
    resolve(&mut declined);
    assert_eq!(declined.object_view(legendary).zone, Zone::Graveyard);
    assert_eq!(declined.object_view(rat).zone, Zone::Graveyard);

    act(&mut game, target(rat));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    wait_until(&mut game, |game| {
        game.state.pending == Pending::ResolutionCasts { player }
    });
    let copy = game
        .observe(player)
        .resolution_free_casts
        .unwrap()
        .remaining[0];
    let cast = cast_offered_copy(&game, copy);
    let mut unaffordable = game.clone();
    unaffordable.move_object(swamp, Zone::Exile);
    reject(&mut unaffordable, cast.clone());
    act(&mut game, cast);
    act(&mut game, Action::TapMana { card: swamp });
    pay(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    resolve(&mut game);
    assert_eq!(game.object_view(rat).zone, Zone::Exile);
    let token = game.object_view(copy.card);
    assert!(token.is_token());
    assert_eq!(token.zone, Zone::Battlefield);
    assert_eq!(token.card, game.object_view(rat).card);
    assert_eq!(token.controller, player);
}

#[test]
fn niv_mizzet_supreme_distinguishes_mono_spells_and_grants_exactly_two_color_jump_start() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let niv = put(&mut game, player, "Niv-Mizzet, Supreme", Zone::Battlefield);
    let helix = put(&mut game, player, "Lightning Helix", Zone::Graveyard);
    let shock = put(&mut game, player, "Shock", Zone::Graveyard);
    let discard = put(&mut game, player, "Forest", Zone::Hand);
    let hostile_mono = put(&mut game, opponent, "Shock", Zone::Hand);
    let hostile_multi = put(&mut game, opponent, "Lightning Helix", Zone::Hand);
    assert!(game.keywords(niv).contains(Keywords::FLYING));
    let mut targeted = game.clone();
    act(&mut targeted, Action::Pass);
    act(&mut targeted, Action::AnnounceCast { card: hostile_mono });
    reject(&mut targeted, target(niv));
    let mut targeted = game.clone();
    act(&mut targeted, Action::Pass);
    act(
        &mut targeted,
        Action::AnnounceCast {
            card: hostile_multi,
        },
    );
    act(&mut targeted, target(niv));
    pay(&mut targeted);
    settle(&mut targeted);
    assert_eq!(targeted.object_view(niv).damage, 3);

    let jump = |card| Action::AnnounceJumpStart {
        object: game.object_ref(card),
        face: CastFace::Normal,
        method: CastMethod::Normal,
        flash_surcharge: false,
    };
    let wrong = jump(shock);
    let right = jump(helix);
    reject(&mut game, wrong);
    act(&mut game, right);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    for _ in 0..8 {
        if matches!(game.state.pending, Pending::AdditionalCost { .. }) {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::FinishTargets
                    | Action::BeginOrderedCosts
                    | Action::ChooseCastCost { .. }
                    | Action::PayCosts { .. }
            )
        });
    }
    let object = game.object_ref(discard);
    act(&mut game, Action::ChooseAdditionalCost { object });
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(helix).zone, Zone::Exile);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[opponent.index()].life, 17);
    assert_eq!(game.state.players[player.index()].life, 23);
}

#[test]
fn tyvar_grants_independent_mana_triggers_and_deathtouch_to_only_the_attacking_elves() {
    let player = Player::P0;
    let mut game = scenario(player);
    let tyvar = put(&mut game, player, "Tyvar the Bellicose", Zone::Battlefield);
    let elf = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let absent_elf = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let nonelf = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let bonus = put(&mut game, player, "Badgermole Cub", Zone::Battlefield);

    let mut mana = game.clone();
    act(&mut mana, Action::TapMana { card: elf });
    resolve(&mut mana);
    assert_eq!(mana.counter_count(elf, CounterKind::PlusOne), 1);
    assert_eq!(mana.counter_count(bonus, CounterKind::PlusOne), 1);
    mana.untap_objects(&[elf], untap_rules::UntapCause::Effect);
    act(&mut mana, Action::TapMana { card: elf });
    assert!(mana.state.stack.is_empty());
    assert_eq!(mana.counter_count(elf, CounterKind::PlusOne), 1);
    assert_eq!(mana.counter_count(bonus, CounterKind::PlusOne), 1);

    game.begin_step(Step::BeginCombat);
    declare(&mut game, &[tyvar, elf, nonelf]);
    assert_eq!(game.state.stack.len(), 1);
    resolve(&mut game);
    for id in [tyvar, elf] {
        assert!(game.keywords(id).contains(Keywords::DEATHTOUCH));
    }
    for id in [absent_elf, nonelf] {
        assert!(!game.keywords(id).contains(Keywords::DEATHTOUCH));
    }
}
