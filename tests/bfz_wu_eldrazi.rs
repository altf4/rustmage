use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const PLAYER: Player = Player::P0;
const OTHER: Player = Player::P1;
const C: Mana = [0, 0, 0, 0, 0, 1];

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn select(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn cast_creature(game: &mut Game, name: &str) -> CardId {
    let card = put(game, PLAYER, name, Zone::Hand);
    cast(game, card, None);
    assert_eq!(game.object_view(card).colors, 0, "{name}");
    pass_pair(game);
    assert_eq!(game.object_view(card).colors, 0, "{name}");
    assert!(game.object_view(card).has_subtype("Eldrazi"), "{name}");
    card
}

fn scions(game: &Game, count: usize) -> Vec<CardId> {
    let tokens: Vec<_> = game.controlled_token_ids(PLAYER).collect();
    assert_eq!(tokens.len(), count);
    for &token in &tokens {
        let view = game.object_view(token);
        assert_eq!((view.power, view.toughness, view.colors), (1, 1, 0));
        assert!(view.has_subtype("Eldrazi") && view.has_subtype("Scion"));
    }
    tokens
}

fn dmg(game: &mut Game, source: CardId, target: Target, combat: bool) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(source),
        target,
        amount: 1,
        preventable: true,
        combat,
    }]);
    game.prepare_triggers();
}

#[test]
fn scion_entries_create_their_printed_counts_and_can_pay_immediately() {
    for (name, body, flying, count) in [
        ("Eldrazi Skyspawner", (2, 1), true, 1),
        ("Incubator Drone", (2, 3), false, 1),
        ("Drowner of Hope", (5, 5), false, 2),
    ] {
        let mut game = scenario(PLAYER);
        let source = cast_creature(&mut game, name);
        settle(&mut game);
        assert_eq!(stats(&game, source), body);
        assert_eq!(game.keywords(source).contains(Keywords::FLYING), flying);
        let tokens = scions(&game, count);
        if name == "Drowner of Hope" {
            let enemy = put(&mut game, OTHER, "Grizzly Bears", Zone::Battlefield);
            let wrong = put(&mut game, PLAYER, "Kozilek's Channeler", Zone::Battlefield);
            let wrong = Action::ChooseAdditionalCost {
                object: game.object_ref(wrong),
            };
            let token = Action::ChooseAdditionalCost {
                object: game.object_ref(tokens[1]),
            };
            act(&mut game, activate(source));
            select(&mut game, Target::Card(enemy));
            reject(&mut game, wrong);
            act(&mut game, token);
            if matches!(game.state.pending, Pending::PayCosts { .. }) {
                pay(&mut game);
            }
            assert!(!game.on_battlefield(tokens[1]));
            assert!(!game.object_view(enemy).tapped);
            settle(&mut game);
            assert!(game.object_view(enemy).tapped);
        }
        game.state.players[PLAYER.index()].mana = [0; 6];
        act(
            &mut game,
            Action::ActivateMana {
                card: tokens[0],
                ability: 0,
                counter_payment: Counters::default(),
                payment: [0; 6],
                production: C,
            },
        );
        assert!(!game.on_battlefield(tokens[0]));
        assert_eq!(game.state.players[PLAYER.index()].mana, C);
    }
}

#[test]
fn adverse_conditions_resolves_with_zero_targets_and_only_affects_surviving_targets() {
    let mut game = scenario(PLAYER);
    let spell = put(&mut game, PLAYER, "Adverse Conditions", Zone::Hand);
    let first = put(&mut game, OTHER, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, OTHER, "Hill Giant", Zone::Battlefield);

    let mut zero = game.clone();
    cast(&mut zero, spell, None);
    assert_eq!(zero.object_view(spell).colors, 0);
    settle(&mut zero);
    scions(&zero, 1);
    assert!(!zero.object_view(first).tapped);

    announce(
        &mut game,
        spell,
        &[Target::Card(first), Target::Card(second)],
    );
    game.move_object(first, Zone::Hand);
    let mut both_gone = game.clone();
    both_gone.move_object(second, Zone::Hand);
    settle(&mut both_gone);
    scions(&both_gone, 0);
    settle(&mut game);
    scions(&game, 1);
    assert!(game.object_view(second).tapped);
    game.finish_cleanup();
    assert!(game.object_view(second).tapped);
    game.finish_cleanup();
    game.finish_cleanup();
    assert!(!game.object_view(second).tapped);
}

#[test]
fn ingest_is_limited_to_player_combat_damage_and_tracks_the_damaged_library() {
    for (name, body, keyword) in [
        ("Benthic Infiltrator", (1, 4), Keywords::CANT_BE_BLOCKED),
        ("Mist Intruder", (1, 2), Keywords::FLYING),
        ("Ruination Guide", (3, 2), Keywords::NONE),
        ("Salvage Drone", (1, 1), Keywords::NONE),
    ] {
        let mut game = scenario(PLAYER);
        let source = cast_creature(&mut game, name);
        settle(&mut game);
        assert_eq!(stats(&game, source), body, "{name}");
        assert!(game.keywords(source).contains(keyword), "{name}");
        let enemy = put(&mut game, OTHER, "Grizzly Bears", Zone::Battlefield);
        let flier = put(&mut game, OTHER, "Ornithopter", Zone::Battlefield);
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        game.state.objects[source as usize].summoning_sick = false;
        act(&mut game, Action::Attack { card: source });
        act(&mut game, Action::FinishAttackers);
        assert_eq!(
            game.can_block_pair(enemy, source),
            keyword == Keywords::NONE
        );
        assert_eq!(
            game.can_block_pair(flier, source),
            keyword != Keywords::CANT_BE_BLOCKED
        );
        let their_top = game.top_library_card(OTHER).unwrap();
        let our_top = game.top_library_card(PLAYER).unwrap();
        let mut noncombat = game.clone();
        dmg(&mut noncombat, source, Target::Player(OTHER), false);
        assert!(noncombat.state.stack.is_empty());
        let mut permanent = game.clone();
        dmg(&mut permanent, source, Target::Card(enemy), true);
        assert!(permanent.state.stack.is_empty());
        pass_pair(&mut game);
        act(&mut game, Action::FinishBlockers);
        pass_pair(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(their_top).zone, Zone::Exile, "{name}");
        assert_eq!(game.object_view(our_top).zone, Zone::Library, "{name}");
    }
}

#[test]
fn salvage_drone_optional_death_ability_draws_before_discarding() {
    let mut game = scenario(PLAYER);
    let drone = cast_creature(&mut game, "Salvage Drone");
    let already = put(&mut game, PLAYER, "Mountain", Zone::Hand);
    let draw = game.top_library_card(PLAYER).unwrap();
    let shock = put(&mut game, OTHER, "Shock", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, shock, Some(Target::Card(drone)));
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(draw).zone, Zone::Library);
    assert_eq!(decline.object_view(already).zone, Zone::Hand);
    act(&mut game, Action::ChooseOptional { accept: true });
    discard(&mut game, draw);
    settle(&mut game);
    assert_eq!(game.object_view(draw).zone, Zone::Graveyard);
    assert_eq!(game.object_view(already).zone, Zone::Hand);
}

fn discard(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    assert_eq!(game.object_view(card).zone, Zone::Hand);
    assert!(game.observe(OTHER).actions.is_empty());
    choose(game, |action| {
        matches!(action,
        Action::ChooseHandCard { object: Some(found) } | Action::ChooseEffectObject { object: found }
        if *found == object)
    });
}

#[test]
fn colorless_lords_exclude_themselves_colored_creatures_and_opponents() {
    for (name, base, ally_stats) in [
        ("Ruination Guide", (3, 2), (2, 1)),
        ("Tide Drifter", (0, 5), (1, 2)),
    ] {
        let mut game = scenario(PLAYER);
        let ally = put(&mut game, PLAYER, "Universal Automaton", Zone::Battlefield);
        let foreign = put(&mut game, OTHER, "Universal Automaton", Zone::Battlefield);
        let colored = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
        let lord = cast_creature(&mut game, name);
        settle(&mut game);
        assert_eq!(stats(&game, lord), base);
        assert_eq!(stats(&game, ally), ally_stats);
        assert_eq!(stats(&game, foreign), (1, 1));
        assert_eq!(stats(&game, colored), (2, 2));
        game.change_controller(game.object_ref(lord), OTHER);
        assert_eq!(stats(&game, ally), (1, 1));
        assert_eq!(stats(&game, foreign), ally_stats);
    }
}

#[test]
fn horribly_awry_uses_the_four_mana_value_boundary_and_exiles_on_success() {
    for (victim, zone) in [
        ("Hill Giant", Zone::Exile),
        ("Prowling Serpopard", Zone::Battlefield),
    ] {
        let mut game = scenario(OTHER);
        let target = put(&mut game, OTHER, victim, Zone::Hand);
        let spell = put(&mut game, PLAYER, "Horribly Awry", Zone::Hand);
        cast(&mut game, target, None);
        act(&mut game, Action::Pass);
        cast(&mut game, spell, Some(Target::Spell(target)));
        assert_eq!(game.object_view(spell).colors, 0);
        settle(&mut game);
        assert_eq!(game.object_view(target).zone, zone);
    }
    for name in ["Sphinx of the Final Word", "Divination"] {
        let mut game = scenario(OTHER);
        let target = put(&mut game, OTHER, name, Zone::Hand);
        let spell = put(&mut game, PLAYER, "Horribly Awry", Zone::Hand);
        cast(&mut game, target, None);
        act(&mut game, Action::Pass);
        reject(&mut game, Action::AnnounceCast { card: spell });
    }
}

#[test]
fn spell_shrivel_offers_four_generic_and_exiles_only_if_countered() {
    let mut game = scenario(OTHER);
    let target = put(&mut game, OTHER, "Grizzly Bears", Zone::Hand);
    let spell = put(&mut game, PLAYER, "Spell Shrivel", Zone::Hand);
    cast(&mut game, target, None);
    act(&mut game, Action::Pass);
    cast(&mut game, spell, Some(Target::Spell(target)));
    assert_eq!(game.object_view(spell).colors, 0);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(OTHER));
    let mut pay = game.clone();
    act(
        &mut pay,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 4],
        },
    );
    settle(&mut pay);
    assert!(pay.on_battlefield(target));
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Exile);
}

fn process(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::ProcessExiledCard { object });
}

#[test]
fn processor_activated_costs_move_the_chosen_card_before_tap_or_loot() {
    for (name, body, target_required) in [
        ("Cryptic Cruiser", (3, 3), true),
        ("Oracle of Dust", (3, 5), false),
    ] {
        let mut game = scenario(PLAYER);
        let source = cast_creature(&mut game, name);
        settle(&mut game);
        assert_eq!(stats(&game, source), body);
        let creature = put(&mut game, OTHER, "Grizzly Bears", Zone::Battlefield);
        let own_exile = put(&mut game, PLAYER, "Forest", Zone::Exile);
        reject(&mut game, activate(source));
        let their_exile = put(&mut game, OTHER, "Forest", Zone::Exile);
        let draw = game.top_library_card(PLAYER).unwrap();
        put(&mut game, PLAYER, "Island", Zone::Hand);
        act(&mut game, activate(source));
        if target_required {
            select(&mut game, Target::Card(creature));
        }
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        if game.observe(PLAYER).processor_choice.is_none() {
            choose(&mut game, |a| matches!(a, Action::ChooseCastCost { .. }));
        }
        let object = game.object_ref(own_exile);
        reject(&mut game, Action::ProcessExiledCard { object });
        process(&mut game, their_exile);
        assert_eq!(game.object_view(their_exile).zone, Zone::Graveyard);
        assert!(!game.object_view(creature).tapped);
        assert_eq!(game.object_view(draw).zone, Zone::Library);
        if target_required {
            settle(&mut game);
            assert!(game.object_view(creature).tapped);
        } else {
            pass_pair(&mut game);
            discard(&mut game, draw);
            settle(&mut game);
            assert_eq!(game.object_view(draw).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn processor_entry_targets_precede_optional_choices_and_require_legal_targets() {
    for (name, body, graveyard) in [
        ("Murk Strider", (3, 2), false),
        ("Ulamog's Reclaimer", (2, 5), true),
    ] {
        let mut game = scenario(PLAYER);
        let target = if graveyard {
            put(&mut game, PLAYER, "Shock", Zone::Graveyard)
        } else {
            put(&mut game, OTHER, "Grizzly Bears", Zone::Battlefield)
        };
        let wrong = put(&mut game, OTHER, "Shock", Zone::Graveyard);
        let exiled = put(&mut game, OTHER, "Forest", Zone::Exile);
        let source = cast_creature(&mut game, name);
        assert_eq!(stats(&game, source), body);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
        select(&mut game, Target::Card(target));
        let mut stale = game.clone();
        stale.move_object(target, Zone::Exile);
        settle(&mut stale);
        assert_eq!(stale.object_view(exiled).zone, Zone::Exile);
        assert!(stale.observe(PLAYER).processor_choice.is_none());
        pass_pair(&mut game);
        let mut decline = game.clone();
        act(&mut decline, Action::DeclineProcessing);
        settle(&mut decline);
        assert_eq!(decline.object_view(exiled).zone, Zone::Exile);
        assert_ne!(decline.object_view(target).zone, Zone::Hand);
        process(&mut game, exiled);
        settle(&mut game);
        assert_eq!(game.object_view(exiled).zone, Zone::Graveyard);
        assert_eq!(game.object_view(target).zone, Zone::Hand);
    }
}
