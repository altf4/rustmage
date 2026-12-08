//! Paid rules scenarios for exact MAT combat, exile, and battlefield effects.

use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const O: Player = Player::P1;

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn permanent(game: &mut Game, name: &str) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, None);
    settle(game);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    card
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn attack(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    game.state.passes = 0;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn finish_combat(game: &mut Game) {
    for _ in 0..24 {
        if game.state.step == Step::EndCombat {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishBlockers | Action::PutTrigger { .. }
            )
        });
    }
    panic!("expected combat to finish");
}

#[test]
fn scavengers_keep_only_keywords_from_their_exact_face_up_exiles() {
    let mut game = scenario(P);
    let kite = put(&mut game, O, "Healer's Hawk", Zone::Graveyard);
    let double = put(&mut game, O, "Swiftblade Vindicator", Zone::Graveyard);
    let source = put(&mut game, P, "Urborg Scavengers", Zone::Hand);
    cast(&mut game, source, None);
    resolve_top(&mut game);
    target(&mut game, Target::Card(kite));
    settle(&mut game);
    assert_eq!(game.object_view(kite).zone, Zone::Exile);
    assert!(
        game.keywords(source)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);
    game.state.objects[source as usize].summoning_sick = false;
    attack(&mut game, &[source]);
    target(&mut game, Target::Card(double));
    settle(&mut game);
    assert_eq!(game.object_view(double).zone, Zone::Exile);
    assert!(
        game.keywords(source).contains(
            Keywords::DOUBLE_STRIKE
                .union(Keywords::VIGILANCE)
                .union(Keywords::TRAMPLE)
        )
    );
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 2);
    game.move_object(kite, Zone::Graveyard);
    game.move_object(kite, Zone::Exile);
    assert!(!game.keywords(source).contains(Keywords::FLYING));
    assert!(game.keywords(source).contains(Keywords::DOUBLE_STRIKE));
}

#[test]
fn arni_can_pay_for_a_smaller_entrant_and_the_entrant_can_trigger_again() {
    let mut game = scenario(P);
    let arni = permanent(&mut game, "Arni Metalbrow");
    let larger = put(&mut game, P, "Solemn Simulacrum", Zone::Battlefield);
    let equal = put(&mut game, P, "Solemn Simulacrum", Zone::Hand);
    let smaller = put(&mut game, P, "Bear Cub", Zone::Hand);
    game.state.players[P.index()].mana = [0, 0, 0, 2, 0, 2];
    attack(&mut game, &[larger]);
    resolve_top(&mut game);
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    let invalid = game.object_ref(equal);
    reject(&mut game, Action::PutHandCreature { object: invalid });
    let object = game.object_ref(smaller);
    act(&mut game, Action::PutHandCreature { object });
    assert!(game.object_view(smaller).attacking && game.object_view(smaller).tapped);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].source_identity().unwrap().0.card, arni);
    resolve_top(&mut game);
    act(&mut game, Action::DeclineResolutionMana);
    assert_eq!(game.object_view(equal).zone, Zone::Hand);
}

#[test]
fn jirina_exiles_the_target_graveyard_and_sacrifices_to_protect_humans() {
    let mut game = scenario(P);
    let victim = put(&mut game, O, "Bear Cub", Zone::Graveyard);
    let own = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let human = put(&mut game, P, "Dauntless Veteran", Zone::Battlefield);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let jirina = put(&mut game, P, "Jirina, Dauntless General", Zone::Hand);
    cast(&mut game, jirina, None);
    resolve_top(&mut game);
    target(&mut game, Target::Player(O));
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Exile);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: jirina,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(jirina).zone, Zone::Graveyard);
    settle(&mut game);
    assert!(
        game.keywords(human)
            .contains(Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE))
    );
    assert!(
        !game
            .keywords(bear)
            .intersects(Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE))
    );
}

#[test]
fn funeral_uses_the_greatest_exiled_value_and_reduces_legendary_spells() {
    let mut game = scenario(P);
    let small = put(&mut game, P, "Jirina, Dauntless General", Zone::Graveyard);
    let large = put(&mut game, P, "Karn, Legacy Reforged", Zone::Graveyard);
    let funeral = put(&mut game, P, "The Kenriths' Royal Funeral", Zone::Hand);
    cast(&mut game, funeral, None);
    resolve_top(&mut game);
    target(&mut game, Target::Card(small));
    target(&mut game, Target::Card(large));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 15);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 5);
    assert_eq!(game.object_view(small).zone, Zone::Exile);
    assert_eq!(game.object_view(large).zone, Zone::Exile);

    let legend = put(&mut game, P, "Karn, Legacy Reforged", Zone::Hand);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 3];
    cast(&mut game, legend, None);
    settle(&mut game);
    assert_eq!(game.object_view(legend).zone, Zone::Battlefield);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn exactly_one_life_loss_grows_the_kingpin_and_grants_play_to_its_controller() {
    let mut game = scenario(P);
    let source = permanent(&mut game, "Ob Nixilis, Captive Kingpin");
    assert!(
        game.keywords(source)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    let top = put(&mut game, P, "Shock", Zone::Library);
    let mana = put(&mut game, O, "Treasure Dredger", Zone::Battlefield);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: mana,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);
    assert_eq!(game.object_view(top).zone, Zone::Exile);
    assert!(game.observe(P).exile_permissions.iter().any(|row| {
        row.player == P
            && row.object == game.object_ref(top)
            && row.expiry == ExilePlayExpiry::StartOfNextEndStep(P)
    }));
    act(&mut game, Action::AnnounceExile { card: top });
    target(&mut game, Target::Player(O));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);
}

#[test]
fn rebuilding_a_land_creates_three_land_creatures_with_the_copy_exceptions() {
    let mut game = scenario(P);
    let land = put(&mut game, O, "Mountain", Zone::Battlefield);
    game.state.objects[land as usize].tapped = true;
    let spell = put(&mut game, P, "Rebuild the City", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(land)));
    settle(&mut game);
    let observation = game.observe(P);
    let tokens: Vec<_> = observation
        .objects
        .iter()
        .filter(|object| object.token.is_some() && object.zone == Zone::Battlefield)
        .collect();
    assert_eq!(tokens.len(), 3);
    for token in tokens {
        assert_eq!(token.name, "Mountain");
        assert_eq!(token.controller, P);
        assert_eq!(token.kinds & (1 | 2), 1 | 2);
        assert_eq!((token.power, token.toughness), (3, 3));
        assert!(
            token
                .keywords
                .contains(Keywords::VIGILANCE.union(Keywords::MENACE))
        );
        assert!(!token.tapped);
    }
    assert!(game.object_view(land).tapped);
    assert_eq!(game.object_view(land).controller, O);
}

#[test]
fn samut_draws_for_a_recent_creatures_combat_hit_only() {
    let mut game = scenario(P);
    let old = put(&mut game, P, "Fanatical Firebrand", Zone::Battlefield);
    game.state.entered_this_turn = None;
    let source = permanent(&mut game, "Samut, Vizier of Naktamun");
    assert!(
        game.keywords(source).contains(
            Keywords::FIRST_STRIKE
                .union(Keywords::HASTE)
                .union(Keywords::VIGILANCE)
        )
    );
    let new = permanent(&mut game, "Fanatical Firebrand");
    attack(&mut game, &[old, source, new]);
    finish_combat(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
    assert!(!game.object_view(source).tapped);
}

#[test]
fn sarkhan_discounts_a_dragon_and_copies_its_values_under_the_same_name() {
    let mut game = scenario(P);
    let source = permanent(&mut game, "Sarkhan, Soul Aflame");
    let dragon = put(&mut game, P, "Shivan Dragon", Zone::Hand);
    game.state.players[P.index()].mana = [0, 0, 0, 2, 0, 3];
    let reference = game.object_ref(source);
    cast(&mut game, dragon, None);
    resolve_top(&mut game);
    resolve_top(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_ref(source), reference);
    assert_eq!(game.object_view(source).name, "Sarkhan, Soul Aflame");
    assert!(game.object_view(source).is_legendary());
    assert!(game.object_view(source).has_subtype("Dragon"));
    assert_eq!(stats(&game, source), (5, 5));
    game.finish_cleanup();
    assert_eq!(stats(&game, source), (2, 4));
}

#[test]
fn karn_sizes_itself_by_artifact_value_and_adds_restricted_mana_on_upkeep() {
    let mut game = scenario(P);
    let source = permanent(&mut game, "Karn, Legacy Reforged");
    assert_eq!(stats(&game, source), (5, 5));
    let large = put(&mut game, O, "Darksteel Colossus", Zone::Battlefield);
    assert_eq!(stats(&game, source), (5, 5));
    game.change_controller(game.object_ref(large), P);
    assert_eq!(stats(&game, source), (11, 11));
    game.move_object(large, Zone::Exile);
    assert_eq!(stats(&game, source), (5, 5));
    let own = put(&mut game, P, "Short Bow", Zone::Battlefield);
    game.state.players[P.index()].mana = [0; 6];
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    let lots = game.observe(P).mana_lots;
    assert_eq!(lots[0].amounts, [0, 0, 0, 0, 0, 2]);
    assert_eq!(lots[0].retention, ManaRetention::Turn);
    assert_eq!(
        lots[0].restriction,
        ManaRestrictionView::ExceptNonArtifactSpells
    );
    assert_eq!(game.object_view(own).zone, Zone::Battlefield);
}

#[test]
fn ruins_offers_colorless_mana_or_two_counters_on_a_new_nonhuman() {
    let mut game = scenario(P);
    let ruins = put(&mut game, P, "Drannith Ruins", Zone::Hand);
    act(&mut game, Action::PlayLand { card: ruins });
    let old = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    game.state.entered_this_turn = None;
    let fresh = permanent(&mut game, "Bear Cub");
    let human = permanent(&mut game, "Dauntless Veteran");
    let mut mana_branch = game.clone();
    let before = mana_branch.state.players[P.index()].mana[5];
    choose(&mut mana_branch, |action| {
        matches!(action, Action::ActivateMana { card, production, .. }
            if *card == ruins && *production == [0, 0, 0, 0, 0, 1])
            || matches!(action, Action::TapMana { card } if *card == ruins)
    });
    assert_eq!(mana_branch.state.players[P.index()].mana[5], before + 1);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: ruins,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    for card in [old, human] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    target(&mut game, Target::Card(fresh));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(fresh, CounterKind::PlusOne), 2);
    assert!(game.object_view(ruins).tapped);
}

#[test]
fn danitha_allows_one_own_turn_aura_or_equipment_cast_from_the_graveyard() {
    let mut game = scenario(P);
    let source = permanent(&mut game, "Danitha, New Benalia's Light");
    assert!(
        game.keywords(source).contains(
            Keywords::VIGILANCE
                .union(Keywords::TRAMPLE)
                .union(Keywords::LIFELINK)
        )
    );
    let aura = put(&mut game, P, "Pacifism", Zone::Graveyard);
    let equipment = put(&mut game, P, "Short Bow", Zone::Graveyard);
    let target_creature = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    let announce = |game: &Game, card| Action::AnnounceSourceGraveyard {
        card,
        source: game.object_ref(source),
        play_kind: SourcePlayKind::GraveyardAuraOrEquipment,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    let action = announce(&game, aura);
    let equipment_action = announce(&game, equipment);
    assert!(game.legal_actions().contains(&equipment_action));
    act(&mut game, action);
    target(&mut game, Target::Card(target_creature));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(target_creature))
    );
    assert_eq!(game.counter_count(aura, CounterKind::Finality), 0);
    reject(&mut game, equipment_action);
}

#[test]
fn rocco_observes_either_player_and_pia_only_her_controllers_exile_plays() {
    let mut game = scenario(P);
    let rocco = permanent(&mut game, "Rocco, Street Chef");
    let pia = permanent(&mut game, "Pia Nalaar, Consul of Revival");
    let own = put(&mut game, P, "Shock", Zone::Library);
    let opposing_land = put(&mut game, O, "Mountain", Zone::Library);
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert!(game.observe(P).exile_permissions.iter().any(|row| {
        row.player == O
            && row.object == game.object_ref(opposing_land)
            && row.expiry == ExilePlayExpiry::StartOfNextEndStep(P)
    }));

    act(&mut game, Action::AnnounceExile { card: own });
    target(&mut game, Target::Player(O));
    pay(&mut game);
    for _ in 0..2 {
        if !matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            break;
        }
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    target(&mut game, Target::Card(rocco));
    settle(&mut game);
    assert_eq!(game.counter_count(rocco, CounterKind::PlusOne), 1);
    assert_eq!(game.state.players[O.index()].life, 18);
    let thopters = |game: &Game| {
        game.observe(P)
            .objects
            .into_iter()
            .filter(|o| {
                o.zone == Zone::Battlefield && o.token.is_some() && o.has_subtype("Thopter")
            })
            .collect::<Vec<_>>()
    };
    let first = thopters(&game);
    assert_eq!(first.len(), 1);
    assert!(
        first[0]
            .keywords
            .contains(Keywords::HASTE.union(Keywords::FLYING))
    );

    game.finish_cleanup();
    game.begin_step(Step::Main1);
    act(
        &mut game,
        Action::PlayLand {
            card: opposing_land,
        },
    );
    target(&mut game, Target::Card(pia));
    settle(&mut game);
    assert_eq!(game.counter_count(pia, CounterKind::PlusOne), 1);
    assert_eq!(thopters(&game).len(), 1);
    let foods = game
        .observe(P)
        .objects
        .into_iter()
        .filter(|o| o.zone == Zone::Battlefield && o.token.is_some() && o.has_subtype("Food"))
        .count();
    assert_eq!(foods, 2);
}

#[test]
fn sigarda_protects_other_permanents_and_only_her_controller_sees_the_top() {
    let mut game = scenario(P);
    let sigarda = permanent(&mut game, "Sigarda, Font of Blessings");
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let opposing_land = put(&mut game, O, "Forest", Zone::Battlefield);
    let top = put(&mut game, P, "Dauntless Veteran", Zone::Library);
    assert!(game.keywords(land).contains(Keywords::HEXPROOF));
    assert!(!game.keywords(sigarda).contains(Keywords::HEXPROOF));
    assert!(!game.keywords(opposing_land).contains(Keywords::HEXPROOF));
    let exact = game.object_ref(top);
    assert_eq!(
        game.observe(P).known_library_top[P.index()]
            .as_ref()
            .unwrap()
            .object,
        exact
    );
    assert!(game.observe(O).known_library_top[P.index()].is_none());
    cast(&mut game, top, None);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Battlefield);
}
