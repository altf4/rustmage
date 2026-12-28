use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const TREASURE: Card = Card::from_catalogue_id(5302);

fn cast_named(game: &mut Game, player: Player, name: &str, target: Option<Target>) -> CardId {
    let id = put(game, player, name, Zone::Hand);
    cast(game, id, target);
    id
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn start_step(game: &mut Game, step: Step) {
    game.begin_step(step);
    game.give_priority();
    game.prepare_triggers();
}

fn attack(game: &mut Game, id: CardId) {
    start_step(game, Step::BeginCombat);
    pass_pair(game);
    act(game, Action::Attack { card: id });
    act(game, Action::FinishAttackers);
}

fn select_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn finish_ability_payment(game: &mut Game, objects: &[CardId]) {
    let mut next = 0;
    for _ in 0..24 {
        if game.state.announcing.is_none() {
            assert_eq!(next, objects.len());
            return;
        }
        let object = objects.get(next).map(|&id| game.object_ref(id));
        let action = game
            .legal_actions()
            .into_iter()
            .find(|action| match action {
                Action::ChooseAdditionalCost { object: offered } => Some(*offered) == object,
                Action::BeginOrderedCosts | Action::PayCosts { .. } | Action::FinishTargets => true,
                _ => false,
            })
            .unwrap_or_else(|| panic!("missing payment action at {:?}", game.state.pending));
        next += usize::from(matches!(action, Action::ChooseAdditionalCost { .. }));
        act(game, action);
    }
    panic!("ability payment did not finish");
}

fn treasures(game: &Game, player: Player) -> Vec<CardId> {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).card == TREASURE)
        .collect()
}

fn reach(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..24 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("did not reach the expected decision");
}

#[test]
fn arguel_pays_life_draws_and_transforms_into_a_two_ability_land() {
    let mut game = scenario(P);
    let source = cast_named(
        &mut game,
        P,
        "Arguel's Blood Fast // Temple of Aclazotz",
        None,
    );
    settle(&mut game);
    game.state.players[P.index()].life = 7;
    let drawn = put(&mut game, P, "Mountain", Zone::Library);
    act(&mut game, activation(source, 0));
    finish_ability_payment(&mut game, &[]);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 5);
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);

    start_step(&mut game, Step::Upkeep);
    reach(&mut game, |g| {
        g.legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
    });
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(source).card.name(), "Temple of Aclazotz");

    let mut mana = game.clone();
    let black = mana.state.players[P.index()].mana[2];
    choose(
        &mut mana,
        |action| matches!(action, Action::ActivateMana { card, production, .. } if *card == source && *production == [0, 0, 1, 0, 0, 0]),
    );
    assert_eq!(mana.state.players[P.index()].mana[2], black + 1);

    let creature = put(&mut game, P, "Colossal Dreadmaw", Zone::Battlefield);
    act(&mut game, activation(source, 1));
    finish_ability_payment(&mut game, &[creature]);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 11);
}

#[test]
fn boneyard_uses_actual_exiles_and_reanimates_the_selected_public_pile() {
    let mut game = scenario(P);
    let ours = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let theirs = put(&mut game, Q, "Grizzly Bears", Zone::Graveyard);
    let spell = put(&mut game, P, "Boneyard Parley", Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Card(ours), Target::Card(theirs)],
    );
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    assert!(game.observe(P).library_piles.is_some());
    for (id, pile) in [(ours, LibraryPile::First), (theirs, LibraryPile::Second)] {
        let object = game.object_ref(id);
        assert_eq!(game.object_view(id).zone, Zone::Exile);
        act(&mut game, Action::AssignLibraryPile { object, pile });
    }
    assert_eq!(game.actor(), Some(P));
    act(
        &mut game,
        Action::ChooseLibraryPile {
            pile: LibraryPile::Second,
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(ours).zone, Zone::Graveyard);
    assert_eq!(game.object_view(theirs).zone, Zone::Battlefield);
    assert_eq!(game.object_view(theirs).controller, P);
    assert_eq!(game.object_view(theirs).owner, Q);
}

#[test]
fn tracker_exiles_the_surviving_opposing_graveyard_target_and_explores() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Deadeye Tracker", Zone::Battlefield);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let first = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    let second = put(&mut game, Q, "Shock", Zone::Graveyard);
    let found = put(&mut game, P, "Forest", Zone::Library);
    act(&mut game, activation(source, 0));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    select_target(&mut game, Target::Card(first));
    select_target(&mut game, Target::Card(second));
    finish_targets(&mut game);
    finish_ability_payment(&mut game, &[]);
    game.move_object(second, Zone::Hand);
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    assert_eq!(game.object_view(second).zone, Zone::Hand);
    assert_eq!(game.object_view(found).zone, Zone::Hand);
    assert!(game.object_view(source).tapped);
}

#[test]
fn ancient_returns_only_after_three_distinct_untapped_vampires_pay() {
    let mut game = scenario(P);
    let ancient = put(&mut game, P, "Deathless Ancient", Zone::Graveyard);
    let first = put(&mut game, P, "Dusk Legion Zealot", Zone::Battlefield);
    let second = put(&mut game, P, "Vampire of the Dire Moon", Zone::Battlefield);
    put(&mut game, Q, "Dusk Legion Zealot", Zone::Battlefield);
    reject(&mut game, activation(ancient, 0));
    let third = put(&mut game, P, "Vampire of the Dire Moon", Zone::Battlefield);
    game.state.objects[third as usize].summoning_sick = true;
    act(&mut game, activation(ancient, 0));
    finish_ability_payment(&mut game, &[first, second, third]);
    settle(&mut game);
    assert_eq!(game.object_view(ancient).zone, Zone::Hand);
    assert!(
        [first, second, third]
            .into_iter()
            .all(|id| game.object_view(id).tapped)
    );
}

#[test]
fn grim_call_returns_each_available_subtype_in_its_printed_order() {
    let mut game = scenario(P);
    let pirate = put(&mut game, P, "Wily Goblin", Zone::Graveyard);
    let vampire = put(&mut game, P, "Dusk Legion Zealot", Zone::Graveyard);
    let merfolk = put(&mut game, P, "Merfolk Mistbinder", Zone::Graveyard);
    let other = put(&mut game, Q, "Wily Goblin", Zone::Graveyard);
    cast_named(&mut game, P, "Grim Captain's Call", None);
    pass_pair(&mut game);
    for id in [pirate, vampire, merfolk] {
        let object = game.object_ref(id);
        act(&mut game, Action::SelectGraveyardReturn { object });
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
    settle(&mut game);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
}

fn raiders_wake_after_raid_discard() -> (Game, CardId) {
    let mut game = scenario(P);
    put(&mut game, P, "Raiders' Wake", Zone::Battlefield);
    let creature = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let card = put(&mut game, Q, "Mountain", Zone::Hand);
    attack(&mut game, creature);
    start_step(&mut game, Step::End);
    reach(&mut game, |g| {
        g.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Player(Q),
        })
    });
    select_target(&mut game, Target::Player(Q));
    finish_targets(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    act(&mut game, Action::Discard { card });
    (game, card)
}

#[test]
fn wake_forces_the_raid_discard_and_loses_two_for_each_actual_discard() {
    let (mut game, card) = raiders_wake_after_raid_discard();
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn opposing_copy_of_raiders_wake_still_drains_the_original_discarder() {
    let (mut game, _) = raiders_wake_after_raid_discard();
    let [original] = game.state.stack.as_slice() else {
        panic!("one discard trigger");
    };
    assert_eq!(original.controller, P);
    assert_eq!(original.discard_event.unwrap().player, Q);
    let trigger = original.id;

    game.state.players[Q.index()].mana = [0, 0, 0, 3, 0, 0];
    assert_eq!(game.actor(), Some(P));
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(Q));
    let favor = put(&mut game, Q, "Return the Favor", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: favor });
    act(&mut game, Action::ChooseMode { mode: 0 });
    select_target(&mut game, Target::Stack(trigger));
    finish_targets(&mut game);
    pay(&mut game);
    pass_pair(&mut game);

    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.controller, Q);
    assert_eq!(copy.discard_event.unwrap().player, Q);
    pass_pair(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.state.players[Q.index()].life, 18);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.state.players[Q.index()].life, 16);
}

#[test]
fn barrage_deals_damage_then_returns_only_after_a_declared_attack() {
    let mut game = scenario(P);
    let barrage = cast_named(&mut game, P, "Repeating Barrage", Some(Target::Player(Q)));
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 17);
    reject(&mut game, activation(barrage, 0));
    let attacker = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    attack(&mut game, attacker);
    game.state.players[P.index()].mana[3] = 5;
    act(&mut game, activation(barrage, 0));
    finish_ability_payment(&mut game, &[]);
    settle(&mut game);
    assert_eq!(game.object_view(barrage).zone, Zone::Hand);
}

#[test]
fn revel_counts_opposing_deaths_and_wins_only_with_ten_live_treasures() {
    let mut game = scenario(P);
    put(&mut game, P, "Revel in Riches", Zone::Battlefield);
    let rival = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    cast_named(&mut game, P, "Shock", Some(Target::Card(own)));
    settle(&mut game);
    assert!(treasures(&game, P).is_empty());
    cast_named(&mut game, P, "Shock", Some(Target::Card(rival)));
    settle(&mut game);
    assert_eq!(treasures(&game, P).len(), 1);
    for _ in 0..9 {
        spawn(&mut game, P, TREASURE, Zone::Battlefield);
    }
    start_step(&mut game, Step::Upkeep);
    let mut denied = game.clone();
    let lost = treasures(&denied, P)[0];
    denied.move_object(lost, Zone::Exile);
    settle(&mut denied);
    assert_eq!(denied.outcome(), None);
    settle(&mut game);
    assert_eq!(game.outcome(), Some(Outcome::Winner(P)));
}

#[test]
fn ruin_raider_puts_the_revealed_card_in_hand_and_loses_its_mana_value() {
    let mut game = scenario(P);
    put(&mut game, P, "Ruin Raider", Zone::Battlefield);
    let attacker = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let found = put(&mut game, P, "Hill Giant", Zone::Library);
    attack(&mut game, attacker);
    start_step(&mut game, Step::End);
    settle(&mut game);
    assert_eq!(game.object_view(found).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].life, 16);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
}

#[test]
fn knave_can_convert_a_creature_to_two_treasures_and_sacrifice_three_for_a_card() {
    let mut game = scenario(P);
    let knave = put(&mut game, P, "Ruthless Knave", Zone::Battlefield);
    let victim = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    spawn(&mut game, P, TREASURE, Zone::Battlefield);
    act(&mut game, activation(knave, 0));
    finish_ability_payment(&mut game, &[victim]);
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    let created = treasures(&game, P);
    assert_eq!(created.len(), 3);
    act(&mut game, activation(knave, 1));
    finish_ability_payment(&mut game, &created);
    settle(&mut game);
    assert!(treasures(&game, P).is_empty());
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn arsonist_makes_the_opponent_sacrifice_any_permanent_only_after_raid() {
    for raid in [false, true] {
        let mut game = scenario(P);
        let land = put(&mut game, Q, "Forest", Zone::Battlefield);
        if raid {
            let attacker = put(&mut game, P, "Bear Cub", Zone::Battlefield);
            attack(&mut game, attacker);
            start_step(&mut game, Step::Main2);
            game.state.players[P.index()].mana[3] = 5;
        }
        cast_named(&mut game, P, "Storm Fleet Arsonist", None);
        if raid {
            pass_pair(&mut game);
            select_target(&mut game, Target::Player(Q));
            finish_targets(&mut game);
            pass_pair(&mut game);
            assert_eq!(game.actor(), Some(Q));
            let object = game.object_ref(land);
            act(&mut game, Action::Sacrifice { object });
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(land).zone,
            if raid {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn sunbird_reveals_the_hand_spells_full_value_and_casts_an_equal_face_for_free() {
    let mut game = scenario(P);
    put(&mut game, P, "Sunbird's Invocation", Zone::Battlefield);
    let hidden = put(&mut game, P, "Forest", Zone::Library);
    let land = put(&mut game, P, "Mountain", Zone::Library);
    let fae = put(&mut game, P, "Fae of Wishes", Zone::Library);
    cast_named(&mut game, P, "Grizzly Bears", None);
    reach(&mut game, |g| {
        g.state.pending == (Pending::ResolutionCasts { player: P })
    });
    let view = game.observe(Q).library_cast_look.unwrap();
    assert!(view.public);
    assert_eq!(
        view.cards.iter().map(|card| card.id).collect::<Vec<_>>(),
        [fae, land]
    );
    let object = game.object_ref(fae);
    reject(
        &mut game,
        Action::CastRevealedDuringResolution {
            object,
            face: CastFace::Adventure,
        },
    );
    act(
        &mut game,
        Action::CastRevealedDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    finish_ability_payment(&mut game, &[]);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Free
    );
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert_eq!(game.object_view(fae).zone, Zone::Battlefield);
    assert_eq!(game.top_library_card(P), Some(hidden));
}

#[test]
fn diplomacy_reveals_before_the_opponent_pays_for_separate_cards() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Island", Zone::Library);
    let second = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let third = put(&mut game, P, "Mountain", Zone::Library);
    game.state.players[Q.index()].life = 4;
    cast_named(&mut game, P, "Sword-Point Diplomacy", None);
    pass_pair(&mut game);
    let view = game.observe(Q).revealed_library_life.unwrap();
    assert_eq!(
        view.remaining.iter().map(|row| row.id).collect::<Vec<_>>(),
        [third, second, first]
    );
    let object = game.object_ref(second);
    act(&mut game, Action::ChooseEffectObject { object });
    assert_eq!(game.actor(), Some(Q));
    act(&mut game, Action::PayResolutionLife);
    assert_eq!(game.object_view(second).zone, Zone::Library);
    let object = game.object_ref(first);
    act(&mut game, Action::ChooseEffectObject { object });
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 1);
    assert_eq!(game.object_view(second).zone, Zone::Exile);
    for id in [first, third] {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
}

#[test]
fn vance_grants_only_the_exact_nonland_and_transforms_on_its_third_spell() {
    let mut game = scenario(P);
    let vance = put(
        &mut game,
        P,
        "Vance's Blasting Cannons // Spitfire Bastion",
        Zone::Battlefield,
    );
    let hit = put(&mut game, P, "Shock", Zone::Library);
    let mut land_branch = game.clone();
    let land = put(&mut land_branch, P, "Mountain", Zone::Library);
    start_step(&mut land_branch, Step::Upkeep);
    settle(&mut land_branch);
    assert_eq!(land_branch.object_view(land).zone, Zone::Exile);
    reject(&mut land_branch, Action::PlayLand { card: land });

    start_step(&mut game, Step::Upkeep);
    settle(&mut game);
    assert_eq!(game.object_view(hit).zone, Zone::Exile);
    start_step(&mut game, Step::Main1);
    game.state.players[P.index()].mana[3] = 8;
    act(&mut game, Action::AnnounceExile { card: hit });
    select_target(&mut game, Target::Player(Q));
    finish_targets(&mut game);
    finish_ability_payment(&mut game, &[]);
    settle(&mut game);
    cast_named(&mut game, P, "Wily Goblin", None);
    settle(&mut game);
    assert_ne!(game.object_view(vance).card.name(), "Spitfire Bastion");
    cast_named(&mut game, P, "Wily Goblin", None);
    reach(&mut game, |g| {
        g.legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
    });
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(vance).card.name(), "Spitfire Bastion");
    let mut mana = game.clone();
    let old = mana.state.players[P.index()].mana[3];
    choose(
        &mut mana,
        |action| matches!(action, Action::ActivateMana { card, production, .. } if *card == vance && *production == [0, 0, 0, 1, 0, 0]),
    );
    assert_eq!(mana.state.players[P.index()].mana[3], old + 1);

    act(&mut game, activation(vance, 1));
    select_target(&mut game, Target::Player(Q));
    finish_targets(&mut game);
    finish_ability_payment(&mut game, &[]);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 15);
}
