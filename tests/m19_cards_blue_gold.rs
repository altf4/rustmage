//! Actual Core Set 2019 blue and multicolor spell, entry, and combat outcomes.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const O: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn enter(game: &mut Game, player: Player, name: &str) -> CardId {
    let card = put(game, player, name, Zone::Hand);
    cast(game, card, None);
    settle(game);
    card
}

fn attack_phase(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn combat_to(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..32 {
        if ready(game) {
            return;
        }
        choose(game, |a| {
            matches!(
                a,
                Action::Pass | Action::PutTrigger { .. } | Action::AssignDamage { .. }
            )
        });
    }
    panic!("combat did not reach the required decision");
}

fn board_tokens(game: &Game, player: Player) -> Vec<ObjectView> {
    game.observe(player)
        .objects
        .into_iter()
        .filter(|o| o.zone == Zone::Battlefield && o.controller == player && o.is_token())
        .collect()
}

#[test]
fn aether_tunnel_and_dwindle_apply_separate_combat_rules() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    let tunnel = put(&mut game, P, "Aether Tunnel", Zone::Hand);
    cast(&mut game, tunnel, Some(Target::Card(attacker)));
    settle(&mut game);
    assert_eq!(stats(&game, attacker), (3, 2));
    assert!(!game.can_block_pair(blocker, attacker));
    game.move_object(tunnel, Zone::Graveyard);
    assert!(game.can_block_pair(blocker, attacker));

    let dwindle = put(&mut game, P, "Dwindle", Zone::Hand);
    cast(&mut game, dwindle, Some(Target::Card(blocker)));
    settle(&mut game);
    assert_eq!(stats(&game, blocker), (-3, 3));
    attack_phase(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    combat_to(&mut game, |g| g.state.pending == Pending::Blockers);
    act(&mut game, Action::Block { attacker, blocker });
    act(&mut game, Action::FinishBlockers);
    game.move_object(dwindle, Zone::Graveyard);
    combat_to(&mut game, |g| g.state.step == Step::Main2);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(game.observe(O).players[O.index()].life, 20);
}

#[test]
fn arcades_draws_for_defender_and_only_defender_assigns_toughness() {
    let mut game = scenario(P);
    let arcades = enter(&mut game, P, "Arcades, the Strategist");
    assert!(
        game.keywords(arcades)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    let wall = put(&mut game, P, "Wall of Mist", Zone::Battlefield);
    let ordinary = put(&mut game, P, "Goblin Locksmith", Zone::Battlefield);
    enter(&mut game, P, "Bear Cub");
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
    enter(&mut game, P, "Wall of Mist");
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    attack_phase(&mut game);
    for card in [wall, ordinary] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    combat_to(&mut game, |g| g.state.pending == Pending::Blockers);
    act(&mut game, Action::FinishBlockers);
    combat_to(&mut game, |g| g.state.step == Step::Main2);
    assert_eq!(game.observe(O).players[O.index()].life, 13);
}

#[test]
fn aven_wind_mage_checks_casts_and_cleans_up_its_bonus() {
    let mut game = scenario(P);
    let mage = enter(&mut game, P, "Aven Wind Mage");
    assert!(game.keywords(mage).contains(Keywords::FLYING));
    let divination = put(&mut game, P, "Divination", Zone::Hand);
    cast(&mut game, divination, None);
    assert_eq!(game.state.stack.len(), 2);
    passes(&mut game);
    assert_eq!(stats(&game, mage), (3, 3));
    passes(&mut game);
    let chill = put(&mut game, P, "Uncomfortable Chill", Zone::Hand);
    cast(&mut game, chill, None);
    settle(&mut game);
    assert_eq!(stats(&game, mage), (4, 4));
    game.finish_cleanup();
    assert_eq!(stats(&game, mage), (2, 2));
}

#[test]
fn aviation_pioneer_creates_the_actual_thopter_on_entry() {
    let mut game = scenario(P);
    let creator = enter(&mut game, P, "Aviation Pioneer");
    assert_eq!(stats(&game, creator), (1, 2));
    let mut tokens = board_tokens(&game, P);
    let token = tokens.pop().unwrap();
    assert!(tokens.is_empty());
    assert_eq!(
        (token.name(), token.kinds, token.colors),
        ("Thopter Token", 17, 0)
    );
    assert_eq!(stats(&game, token.id), (1, 1));
    assert!(token.keywords.contains(Keywords::FLYING));
}

#[test]
fn disperse_uses_the_owners_hand_and_rejects_lands() {
    let mut game = scenario(P);
    let creature = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    game.change_controller(game.object_ref(creature), P);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let spell = put(&mut game, P, "Disperse", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert_eq!(game.object_view(creature).owner, O);
}

#[test]
fn ghostform_allows_zero_or_two_distinct_exact_creatures() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, P, "Ghostform", Zone::Hand);
    let mut zero = game.clone();
    announce(&mut zero, spell, &[]);
    settle(&mut zero);
    assert!(zero.can_block_pair(blocker, first));

    act(&mut game, Action::AnnounceCast { card: spell });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(second),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(!game.can_block_pair(blocker, first));
    assert!(!game.can_block_pair(blocker, second));
    assert!(game.can_block_pair(blocker, other));
    for _ in 0..2 {
        game.begin_step(Step::Cleanup);
        game.finish_cleanup();
    }
    assert!(game.can_block_pair(blocker, first));
}

#[test]
fn both_actual_scry_creatures_offer_private_two_card_order() {
    for (name, size, flying) in [
        ("Horizon Scholar", (4, 4), true),
        ("Omenspeaker", (1, 3), false),
    ] {
        let mut game = scenario(P);
        let first = put(&mut game, P, "Island", Zone::Library);
        let second = put(&mut game, P, "Mountain", Zone::Library);
        let source = put(&mut game, P, name, Zone::Hand);
        cast(&mut game, source, None);
        passes(&mut game);
        passes(&mut game);
        assert_eq!(stats(&game, source), size);
        assert_eq!(game.keywords(source).contains(Keywords::FLYING), flying);
        let look = game.observe(P).library_choice.unwrap();
        assert_eq!(look.remaining.len(), 2);
        assert!(!look.surveil);
        assert!(game.observe(O).library_choice.is_none());
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: second,
                destination: LibraryDestination::Bottom,
            },
        );
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: first,
                destination: LibraryDestination::Top,
            },
        );
        assert_eq!(game.top_library_card(P), Some(first));
        assert_eq!(game.state.players[P.index()].library.first(), Some(&second));
    }
}

#[test]
fn metamorphic_alteration_copies_untargeted_values_until_detached() {
    let mut game = scenario(P);
    let host = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let donor = put(&mut game, O, "Karakyk Guardian", Zone::Battlefield);
    let aura = put(&mut game, P, "Metamorphic Alteration", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(host)));
    passes(&mut game);
    let donor = game.object_ref(donor);
    let action = Action::ChooseEntryValue {
        value: EntryChoiceValue::Object(donor),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(P, game.revision(), index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(stats(&game, host), (6, 5));
    assert!(
        game.keywords(host)
            .contains(Keywords::HEXPROOF.union(Keywords::TRAMPLE))
    );
    game.move_object(donor.card, Zone::Exile);
    assert_eq!(stats(&game, host), (6, 5));
    game.move_object(aura, Zone::Graveyard);
    assert_eq!(stats(&game, host), (2, 2));
}

#[test]
fn mirror_image_can_copy_a_controlled_token_or_decline() {
    let mut game = scenario(P);
    let token_spell = put(&mut game, P, "Raise the Alarm", Zone::Hand);
    cast(&mut game, token_spell, None);
    settle(&mut game);
    let soldier = board_tokens(&game, P)[0].reference;
    let enemy = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    let enemy = game.object_ref(enemy);
    let mirror = put(&mut game, P, "Mirror Image", Zone::Hand);
    cast(&mut game, mirror, None);
    passes(&mut game);
    reject(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(enemy),
        },
    );
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseEntryCopy { object: None });
    assert_eq!(decline.object_view(mirror).zone, Zone::Graveyard);
    act(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(soldier),
        },
    );
    assert_eq!(game.object_view(mirror).zone, Zone::Battlefield);
    assert_eq!(stats(&game, mirror), (1, 1));
    assert!(!game.object_view(mirror).is_token());
    assert!(game.object_view(mirror).has_subtype("Soldier"));
}

#[test]
fn vanilla_scholar_and_intrinsic_evasion_use_actual_creature_rules() {
    let mut game = scenario(P);
    let scholar = enter(&mut game, P, "Tolarian Scholar");
    let herald = enter(&mut game, P, "Mist-Cloaked Herald");
    let blocker = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&game, scholar), (2, 3));
    assert!(game.object_view(scholar).has_subtype("Wizard"));
    assert_eq!(stats(&game, herald), (1, 1));
    assert!(game.can_block_pair(blocker, scholar));
    assert!(!game.can_block_pair(blocker, herald));
}

#[test]
fn mistcaller_costs_its_source_and_exiles_uncast_creatures_until_cleanup() {
    let mut game = scenario(P);
    let caller = enter(&mut game, P, "Mistcaller");
    choose(
        &mut game,
        |a| matches!(a, Action::Activate { card, ability: 0, .. } if *card == caller),
    );
    assert_eq!(game.object_view(caller).zone, Zone::Graveyard);
    assert!(game.observe(O).uncast_creature_entry_exile.is_none());
    settle(&mut game);
    for player in [P, O] {
        let creature = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
        assert_eq!(
            game.move_object(creature, Zone::Battlefield).destination,
            Zone::Exile
        );
    }
    enter(&mut game, P, "Grizzly Bears");
    let tokens = put(&mut game, P, "Raise the Alarm", Zone::Hand);
    cast(&mut game, tokens, None);
    settle(&mut game);
    assert_eq!(board_tokens(&game, P).len(), 2);
    game.finish_cleanup();
    let creature = put(&mut game, O, "Grizzly Bears", Zone::Graveyard);
    assert_eq!(
        game.move_object(creature, Zone::Battlefield).destination,
        Zone::Battlefield
    );
}

#[test]
fn patient_rebuilding_counts_only_milled_graveyard_lands() {
    for replacement in [false, true] {
        let mut game = scenario(P);
        enter(&mut game, P, "Patient Rebuilding");
        if replacement {
            put(&mut game, P, "Rest in Peace", Zone::Battlefield);
        }
        let island = put(&mut game, O, "Island", Zone::Library);
        let spell = put(&mut game, O, "Cancel", Zone::Library);
        let forest = put(&mut game, O, "Forest", Zone::Library);
        game.begin_step(Step::Upkeep);
        game.give_priority();
        game.prepare_triggers();
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(O),
            },
        );
        settle(&mut game);
        let destination = if replacement {
            Zone::Exile
        } else {
            Zone::Graveyard
        };
        for id in [island, spell, forest] {
            assert_eq!(game.object_view(id).zone, destination);
        }
        assert_eq!(
            game.state.players[P.index()].cards_drawn_this_turn,
            if replacement { 0 } else { 2 }
        );
    }
}

#[test]
fn poison_tip_archer_observes_other_creatures_from_both_seats() {
    let mut game = scenario(P);
    let archer = enter(&mut game, P, "Poison-Tip Archer");
    assert!(
        game.keywords(archer)
            .contains(Keywords::REACH.union(Keywords::DEATHTOUCH))
    );
    for player in [P, O] {
        let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.move_object(creature, Zone::Graveyard);
        game.prepare_triggers();
        settle(&mut game);
    }
    game.move_object(archer, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.observe(O).players[O.index()].life, 18);
}

#[test]
fn psychic_corrosion_observes_each_actual_controller_draw() {
    let mut game = scenario(P);
    enter(&mut game, P, "Psychic Corrosion");
    let divination = put(&mut game, P, "Divination", Zone::Hand);
    cast(&mut game, divination, None);
    passes(&mut game);
    assert_eq!(game.state.ordering_triggers.len(), 2);
    for _ in 0..8 {
        if game.state.stack.is_empty() && game.state.pending == Pending::Priority {
            break;
        }
        choose(&mut game, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.players[O.index()].library.len(), 4);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
}

#[test]
fn symbiont_draws_even_when_its_legal_opponent_has_no_card() {
    let mut game = scenario(P);
    let symbiont = put(&mut game, P, "Psychic Symbiont", Zone::Hand);
    cast(&mut game, symbiont, None);
    passes(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(O),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert!(game.keywords(symbiont).contains(Keywords::FLYING));
}

#[test]
fn bloodlord_checks_its_controllers_gain_on_either_end_step() {
    for active in [P, O] {
        let mut game = scenario(active);
        let source = put(&mut game, P, "Regal Bloodlord", Zone::Battlefield);
        assert!(game.keywords(source).contains(Keywords::FLYING));
        let mut other_gain = game.clone();
        other_gain.gain_life(O, 2);
        other_gain.begin_step(Step::End);
        other_gain.give_priority();
        other_gain.prepare_triggers();
        settle(&mut other_gain);
        assert!(board_tokens(&other_gain, P).is_empty());

        game.gain_life(P, 2);
        game.begin_step(Step::End);
        game.give_priority();
        game.prepare_triggers();
        settle(&mut game);
        let bats = board_tokens(&game, P);
        assert_eq!(bats.len(), 1);
        let bat = &bats[0];
        assert_eq!((bat.name(), bat.colors), ("Bat Token", 4));
        assert_eq!(stats(&game, bat.id), (1, 1));
        assert!(bat.keywords.contains(Keywords::FLYING));
    }
}

#[test]
fn sift_draws_three_before_its_required_private_discard() {
    let mut game = scenario(P);
    let discard = put(&mut game, P, "Island", Zone::Library);
    let spell = put(&mut game, P, "Sift", Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 3);
    assert_eq!(game.object_view(discard).zone, Zone::Hand);
    assert!(!game.observe(O).objects.iter().any(|row| row.id == discard));
    act(&mut game, Action::Discard { card: discard });
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
}

#[test]
fn sleep_captures_the_target_seats_existing_creatures() {
    let mut game = scenario(P);
    let asleep = put(&mut game, O, "Bear Cub", Zone::Battlefield);
    let already = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    game.state.objects[already as usize].tapped = true;
    let spell = put(&mut game, P, "Sleep", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(O)));
    settle(&mut game);
    assert!(game.object_view(asleep).tapped);
    assert!(!game.object_view(other).tapped);
    let later = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    game.state.objects[later as usize].tapped = true;
    game.state.active = O;
    game.untap_active_player();
    assert!(game.object_view(asleep).tapped);
    assert!(game.object_view(already).tapped);
    assert!(!game.object_view(later).tapped);
    game.untap_active_player();
    assert!(!game.object_view(asleep).tapped);
}

#[test]
fn switcheroo_exchanges_two_exact_creatures_only_if_both_survive() {
    let mut game = scenario(P);
    let yours = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let theirs = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, P, "Switcheroo", Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Card(yours), Target::Card(theirs)],
    );
    let mut lost = game.clone();
    lost.move_object(theirs, Zone::Exile);
    settle(&mut lost);
    assert_eq!(lost.object_view(yours).controller, P);
    settle(&mut game);
    assert_eq!(game.object_view(yours).controller, O);
    assert_eq!(game.object_view(theirs).controller, P);
    assert_eq!(game.object_view(theirs).owner, O);
}

#[test]
fn uncomfortable_chill_only_shrinks_the_current_enemy_creatures() {
    let mut game = scenario(P);
    let first = put(&mut game, O, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    let yours = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, P, "Uncomfortable Chill", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    let late = put(&mut game, O, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, first), (0, 2));
    assert_eq!(stats(&game, second), (1, 3));
    assert_eq!(stats(&game, yours), (2, 2));
    assert_eq!(stats(&game, late), (2, 2));
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn waterknot_taps_and_skips_only_the_hosts_ordinary_untap() {
    let mut game = scenario(P);
    let host = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut game, P, "Waterknot", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(host)));
    settle(&mut game);
    assert!(game.object_view(host).tapped);
    game.state.active = O;
    game.untap_active_player();
    assert!(game.object_view(host).tapped);
    game.move_object(aura, Zone::Graveyard);
    game.untap_active_player();
    assert!(!game.object_view(host).tapped);
}

#[test]
fn windreader_offers_a_draw_for_each_declared_flyer_from_either_seat() {
    for active in [P, O] {
        let mut game = scenario(active);
        let sphinx = put(&mut game, P, "Windreader Sphinx", Zone::Battlefield);
        let one = put(&mut game, active, "Healer's Hawk", Zone::Battlefield);
        let two = put(&mut game, active, "Watcher in the Mist", Zone::Battlefield);
        let ground = put(&mut game, active, "Bear Cub", Zone::Battlefield);
        assert!(game.keywords(sphinx).contains(Keywords::FLYING));
        attack_phase(&mut game);
        for card in [one, two, ground] {
            act(&mut game, Action::Attack { card });
        }
        act(&mut game, Action::FinishAttackers);
        for accept in [true, false] {
            combat_to(&mut game, |g| {
                g.legal_actions()
                    .contains(&Action::ChooseOptional { accept })
            });
            act(&mut game, Action::ChooseOptional { accept });
        }
        assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
        assert_eq!(game.state.players[O.index()].cards_drawn_this_turn, 0);
    }
}
