//! BRO reprints use their existing set-owned definitions through the real catalogue.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn resolve_to_choice(game: &mut Game, choice: &Action) {
    for _ in 0..12 {
        let actions = game.legal_actions();
        if actions.contains(choice) {
            return;
        }
        choose(game, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("did not reach {choice:?}: {:?}", game.state.pending);
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn activate(source: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card: source,
        ability,
        counter_payment: Counters::default(),
    }
}

fn finish_search(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(game, Action::FinishSearch);
    }
}

#[test]
fn deadly_riposte_rechecks_tapped_creature_before_either_printed_effect() {
    let p = Player::P1;
    let mut game = scenario(p);
    let id = put(&mut game, p, "Deadly Riposte", Zone::Hand);
    let tapped = put(&mut game, p.other(), "Shivan Dragon", Zone::Battlefield);
    let untapped = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[tapped as usize].tapped = true;
    act(&mut game, Action::AnnounceCast { card: id });
    reject(&mut game, target(untapped));
    act(&mut game, target(tapped));
    pay(&mut game);
    let mut stale = game.clone();
    stale.state.objects[tapped as usize].tapped = false;
    settle(&mut stale);
    assert_eq!(stale.state.players[p.index()].life, 20);
    assert_eq!(stale.object_view(tapped).damage, 0);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 22);
    assert_eq!(game.object_view(tapped).damage, 3);
}

#[test]
fn disenchant_accepts_artifacts_and_enchantments_and_rejects_other_creatures() {
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Disenchant", Zone::Hand);
    let artifact = put(&mut game, p, "Goblin Firebomb", Zone::Battlefield);
    let enchantment = put(&mut game, p.other(), "Blanchwood Armor", Zone::Battlefield);
    let creature = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    game.state.objects[enchantment as usize].attached_to = Some(game.object_ref(creature));
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, target(creature));
    for id in [artifact, enchantment] {
        let mut branch = game.clone();
        act(&mut branch, target(id));
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.object_view(id).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(creature).zone, Zone::Battlefield);
    }
}

#[test]
fn painful_quandary_gives_the_casting_opponent_the_choice_and_persists_after_control_changes() {
    let p = Player::P1;
    let mut game = scenario(p);
    let enchantment = put(&mut game, p.other(), "Painful Quandary", Zone::Battlefield);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    let mut empty = game.clone();
    cast(&mut empty, creature, None);
    settle(&mut empty);
    assert_eq!(empty.state.players[p.index()].life, 15);
    assert_eq!(empty.object_view(creature).zone, Zone::Battlefield);
    let mut friendly = game.clone();
    friendly.record_control(friendly.object_ref(enchantment), p, None);
    cast(&mut friendly, creature, None);
    settle(&mut friendly);
    assert_eq!(friendly.state.players[p.index()].life, 20);

    let payment = put(&mut game, p, "Mountain", Zone::Hand);
    cast(&mut game, creature, None);
    game.record_control(game.object_ref(enchantment), p, None);
    let discard = Action::Discard { card: payment };
    resolve_to_choice(&mut game, &discard);
    assert_eq!(game.actor(), Some(p));
    let foreign = game.observe(p.other());
    assert!(foreign.actions.is_empty());
    assert!(!foreign.objects.iter().any(|o| o.reference.card == payment));
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    settle(&mut declined);
    assert_eq!(declined.state.players[p.index()].life, 15);
    assert_eq!(declined.object_view(payment).zone, Zone::Hand);
    act(&mut game, discard);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 20);
    assert_eq!(game.object_view(payment).zone, Zone::Graveyard);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
}

#[test]
fn giant_cindermaw_prohibits_both_players_life_gain_while_it_is_present() {
    let p = Player::P0;
    let mut game = scenario(p);
    let dino = put(&mut game, p, "Giant Cindermaw", Zone::Battlefield);
    assert_eq!(stats(&game, dino), (4, 3));
    assert!(game.keywords(dino).contains(Keywords::TRAMPLE));
    for player in [p, p.other()] {
        game.gain_life(player, 2);
        assert_eq!(game.state.players[player.index()].life, 20);
    }
    game.move_object(dino, Zone::Graveyard);
    for player in [p, p.other()] {
        game.gain_life(player, 2);
        assert_eq!(game.state.players[player.index()].life, 22);
    }
}

#[test]
fn obliterating_bolt_exiles_creatures_and_planeswalkers_and_does_not_require_damage() {
    let p = Player::P1;
    for name in ["Grizzly Bears", "Ajani, Caller of the Pride"] {
        let mut game = scenario(p);
        let victim = put(&mut game, p.other(), name, Zone::Battlefield);
        if name == "Ajani, Caller of the Pride" {
            game.add_counter(victim, CounterKind::Loyalty, 4);
        }
        let spell = put(&mut game, p, "Obliterating Bolt", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(victim)));
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, Zone::Exile, "{name}");
    }
    let mut game = scenario(p);
    let creature = put(&mut game, p.other(), "Shivan Dragon", Zone::Battlefield);
    let spell = put(&mut game, p, "Obliterating Bolt", Zone::Hand);
    let mut unshielded = game.clone();
    cast(&mut unshielded, spell, Some(Target::Card(creature)));
    settle(&mut unshielded);
    assert_eq!(unshielded.object_view(creature).damage, 4);
    game.add_counter(creature, CounterKind::Shield, 1);
    cast(&mut game, spell, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).damage, 0);
    assert_eq!(game.counter_count(creature, CounterKind::Shield), 0);
    let mut left = game.clone();
    left.move_object(creature, Zone::Hand);
    left.move_object(creature, Zone::Battlefield);
    left.move_object(creature, Zone::Graveyard);
    assert_eq!(left.object_view(creature).zone, Zone::Graveyard);
    let mut expired = game.clone();
    expired.finish_cleanup();
    expired.move_object(creature, Zone::Graveyard);
    assert_eq!(expired.object_view(creature).zone, Zone::Graveyard);
    game.move_object(creature, Zone::Graveyard);
    assert_eq!(game.object_view(creature).zone, Zone::Exile);
}

#[test]
fn blanchwood_armor_counts_the_aura_controllers_live_forests_including_nonbasics() {
    let p = Player::P1;
    let mut game = scenario(p);
    let creature = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut game, p, "Blanchwood Armor", Zone::Hand);
    put(&mut game, p, "Forest", Zone::Battlefield);
    let nonbasic = put(&mut game, p, "Temple Garden", Zone::Battlefield);
    cast(&mut game, aura, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (4, 4));
    game.move_object(nonbasic, Zone::Graveyard);
    assert_eq!(stats(&game, creature), (3, 3));
    game.record_control(game.object_ref(aura), p.other(), None);
    assert_eq!(stats(&game, creature), (2, 2));
    put(&mut game, p.other(), "Forest", Zone::Battlefield);
    assert_eq!(stats(&game, creature), (3, 3));
    game.move_object(aura, Zone::Graveyard);
    assert_eq!(stats(&game, creature), (2, 2));
}

#[test]
fn bushwhack_basic_search_is_private_reveals_the_pick_and_shuffles_on_a_miss() {
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Bushwhack", Zone::Hand);
    let basic = put(&mut game, p, "Plains", Zone::Library);
    let nonbasic = put(&mut game, p, "Temple Garden", Zone::Library);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseMode { mode: 0 });
    pay(&mut game);
    resolve_to_choice(&mut game, &Action::ChooseSearch { card: basic });
    assert!(game.observe(p.other()).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: nonbasic });
    let mut missed = game.clone();
    let rng = missed.state.rng;
    act(&mut missed, Action::FinishSearch);
    settle(&mut missed);
    assert_ne!(missed.state.rng, rng);
    assert_eq!(missed.object_view(basic).zone, Zone::Library);
    act(&mut game, Action::ChooseSearch { card: basic });
    finish_search(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(basic).zone, Zone::Hand);
    assert!(
        game.observe(p.other())
            .known_hand
            .contains(&game.object_ref(basic))
    );
}

#[test]
fn giant_growth_applies_to_an_opponents_creature_only_until_cleanup() {
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Giant Growth", Zone::Hand);
    let victim = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(stats(&game, victim), (5, 5));
    game.finish_cleanup();
    assert_eq!(stats(&game, victim), (2, 2));
}

#[test]
fn goblin_firebomb_flashes_in_and_pays_seven_tap_sacrifice_to_destroy_any_permanent() {
    let p = Player::P0;
    let mut game = scenario(p.other());
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(p));
    let bomb = put(&mut game, p, "Goblin Firebomb", Zone::Hand);
    cast(&mut game, bomb, None);
    settle(&mut game);
    if game.actor() != Some(p) {
        act(&mut game, Action::Pass);
    }
    let land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 6];
    reject(&mut game, activate(bomb, 0));
    game.state.players[p.index()].mana[5] = 7;
    act(&mut game, activate(bomb, 0));
    act(&mut game, target(land));
    pay(&mut game);
    assert_eq!(game.object_view(bomb).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    let mut stale = game.clone();
    stale.move_object(land, Zone::Hand);
    stale.move_object(land, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(land).zone, Zone::Battlefield);
    assert_eq!(stale.object_view(bomb).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
}

#[test]
fn demolition_field_requires_an_enemy_nonbasic_then_each_player_may_search_independently() {
    let p = Player::P1;
    let other = p.other();
    let mut game = scenario(p);
    let field = put(&mut game, p, "Demolition Field", Zone::Battlefield);
    let mine = put(&mut game, p, "Evolving Wilds", Zone::Battlefield);
    let basic = put(&mut game, other, "Forest", Zone::Battlefield);
    let opponent_land = put(&mut game, p, "Temple Garden", Zone::Battlefield);
    game.record_control(game.object_ref(opponent_land), other, None);
    let mut mana = game.clone();
    mana.state.players[p.index()].mana = [0; 6];
    choose(
        &mut mana,
        |a| matches!(a, Action::ActivateMana { card, ability: 0, .. } if *card == field),
    );
    assert_eq!(mana.state.players[p.index()].mana, [0, 0, 0, 0, 0, 1]);
    assert!(mana.object_view(field).tapped);

    let p_pick = put(&mut game, p, "Island", Zone::Library);
    let other_pick = put(&mut game, other, "Swamp", Zone::Library);
    let other_wrong = put(&mut game, other, "Temple Garden", Zone::Library);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut game, activate(field, 1));
    reject(&mut game, target(mine));
    reject(&mut game, target(basic));
    act(&mut game, target(opponent_land));
    pay(&mut game);
    assert_eq!(game.object_view(field).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    let mut stale = game.clone();
    stale.move_object(opponent_land, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.object_view(p_pick).zone, Zone::Library);
    assert_eq!(stale.object_view(other_pick).zone, Zone::Library);
    let decision = Action::ChooseOptional { accept: true };
    resolve_to_choice(&mut game, &decision);
    assert_eq!(game.state.pending, Pending::OptionalSearch(other));
    assert_eq!(game.object_view(opponent_land).zone, Zone::Graveyard);
    for opponent_searches in [true, false] {
        let mut branch = game.clone();
        act(
            &mut branch,
            Action::ChooseOptional {
                accept: opponent_searches,
            },
        );
        if opponent_searches {
            assert!(branch.observe(p).search_choice.is_none());
            reject(&mut branch, Action::ChooseSearch { card: other_wrong });
            act(&mut branch, Action::ChooseSearch { card: other_pick });
            finish_search(&mut branch);
            assert_eq!(branch.object_view(other_pick).zone, Zone::Battlefield);
            assert!(!branch.object_view(other_pick).tapped);
        }
        assert_eq!(branch.state.pending, Pending::OptionalSearch(p));
        act(
            &mut branch,
            Action::ChooseOptional {
                accept: !opponent_searches,
            },
        );
        if !opponent_searches {
            act(&mut branch, Action::ChooseSearch { card: p_pick });
            finish_search(&mut branch);
            assert!(!branch.object_view(p_pick).tapped);
        }
        settle(&mut branch);
        assert_eq!(
            branch.object_view(p_pick).zone == Zone::Battlefield,
            !opponent_searches
        );
        assert_eq!(
            branch.object_view(other_pick).zone == Zone::Battlefield,
            opponent_searches
        );
    }
}
