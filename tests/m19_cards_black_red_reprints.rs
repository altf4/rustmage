//! Played checks for the canonical black and red M19 reprints.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn cast_named(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, target);
    card
}

fn enters(game: &mut Game, name: &str) -> CardId {
    let card = cast_named(game, name, None);
    settle(game);
    card
}

fn choose_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn activate(game: &mut Game, card: CardId, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        choose_target(game, target);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    settle(game);
}

fn attack(game: &mut Game, card: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

#[test]
fn canonical_vanilla_reprints_cast_with_their_printed_bodies() {
    for (name, id, printed) in [
        ("Bogstomper", 10677, (6, 5)),
        ("Fire Elemental", 1515, (5, 4)),
        ("Onakke Ogre", 9742, (4, 2)),
        ("Walking Corpse", 9718, (2, 2)),
    ] {
        let mut game = scenario(P);
        let card = enters(&mut game, name);
        assert_eq!(game.object_view(card).card, Card::from_catalogue_id(id));
        assert_eq!(stats(&game, card), printed);
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
}

#[test]
fn act_of_treason_controls_untaps_and_hastes_the_creature_until_cleanup() {
    let mut game = scenario(P);
    let donor = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.state.objects[donor as usize].tapped = true;
    cast_named(&mut game, "Act of Treason", Some(Target::Card(donor)));
    settle(&mut game);
    assert_eq!(game.object_view(donor).controller, P);
    assert!(!game.object_view(donor).tapped);
    assert!(game.keywords(donor).contains(Keywords::HASTE));
    game.finish_cleanup();
    assert_eq!(game.object_view(donor).controller, Q);
}

#[test]
fn child_of_night_lifelink_causes_epicure_to_drain_on_combat_damage() {
    let mut game = scenario(P);
    enters(&mut game, "Epicure of Blood");
    let child = enters(&mut game, "Child of Night");
    game.state.objects[child as usize].summoning_sick = false;
    attack(&mut game, child);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 22);
    assert_eq!(game.state.players[Q.index()].life, 17);
}

#[test]
fn crash_through_draws_after_granting_trample_and_guttersnipe_rewards_its_cast() {
    let mut game = scenario(P);
    let caster = enters(&mut game, "Guttersnipe");
    let opposing = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    cast_named(&mut game, "Crash Through", None);
    settle(&mut game);
    assert!(game.keywords(caster).contains(Keywords::TRAMPLE));
    assert!(!game.keywords(opposing).contains(Keywords::TRAMPLE));
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    game.finish_cleanup();
    assert!(!game.keywords(caster).contains(Keywords::TRAMPLE));
}

#[test]
fn death_baron_buffs_its_diregraf_ghoul_and_walking_corpse_and_other_skeletons() {
    let mut game = scenario(P);
    let baron = enters(&mut game, "Death Baron");
    let ghoul = enters(&mut game, "Diregraf Ghoul");
    let corpse = enters(&mut game, "Walking Corpse");
    let skeleton = put(&mut game, P, "Reassembling Skeleton", Zone::Battlefield);
    let opponent = put(&mut game, Q, "Walking Corpse", Zone::Battlefield);
    assert!(game.object_view(ghoul).tapped);
    assert_eq!(stats(&game, ghoul), (3, 3));
    assert_eq!(stats(&game, corpse), (3, 3));
    for card in [ghoul, corpse, skeleton] {
        assert!(game.keywords(card).contains(Keywords::DEATHTOUCH));
    }
    assert!(!game.keywords(baron).contains(Keywords::DEATHTOUCH));
    assert!(!game.keywords(opponent).contains(Keywords::DEATHTOUCH));
}

#[test]
fn doomed_dissenter_creates_a_zombie_and_infernal_scarring_draws_for_the_bearer() {
    let mut game = scenario(P);
    let bearer = put(&mut game, Q, "Doomed Dissenter", Zone::Battlefield);
    cast_named(&mut game, "Infernal Scarring", Some(Target::Card(bearer)));
    settle(&mut game);
    assert_eq!(stats(&game, bearer), (3, 1));
    cast_named(&mut game, "Shock", Some(Target::Card(bearer)));
    pass_pair(&mut game);
    for _ in 0..12 {
        if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        } else {
            break;
        }
    }
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
    assert_eq!(game.state.players[Q.index()].cards_drawn_this_turn, 1);
    let zombie = game.controlled_token_ids(Q).next().unwrap();
    assert_eq!(stats(&game, zombie), (2, 2));
    assert!(game.has_subtype(zombie, "Zombie"));
}

#[test]
fn duress_reveals_the_hand_and_mind_rot_follows_with_two_separate_discards() {
    let mut game = scenario(P);
    let land = put(&mut game, Q, "Forest", Zone::Hand);
    let creature = put(&mut game, Q, "Bear Cub", Zone::Hand);
    let noncreature = put(&mut game, Q, "Shock", Zone::Hand);
    cast_named(&mut game, "Duress", Some(Target::Player(Q)));
    pass_pair(&mut game);
    for card in [land, creature] {
        let object = game.object_ref(card);
        reject(&mut game, Action::ChooseRevealedDiscard { object });
    }
    let object = game.object_ref(noncreature);
    act(&mut game, Action::ChooseRevealedDiscard { object });
    settle(&mut game);
    cast_named(&mut game, "Mind Rot", Some(Target::Player(Q)));
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: land });
    act(&mut game, Action::Discard { card: creature });
    settle(&mut game);
    for card in [land, creature, noncreature] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn gravedigger_can_decline_then_macabre_waltz_returns_and_discards_exact_cards() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let second = put(&mut game, P, "Hill Giant", Zone::Graveyard);
    cast_named(&mut game, "Gravedigger", None);
    pass_pair(&mut game);
    choose_target(&mut game, Target::Card(first));
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(first).zone, Zone::Graveyard);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(first).zone, Zone::Hand);
    game.move_object(first, Zone::Graveyard);

    let waltz = put(&mut game, P, "Macabre Waltz", Zone::Hand);
    announce(
        &mut game,
        waltz,
        &[Target::Card(first), Target::Card(second)],
    );
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: first });
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Hand);
}

#[test]
fn gravewaker_and_reassembling_skeleton_enter_their_exact_cards_tapped() {
    let mut game = scenario(P);
    let gravewaker = enters(&mut game, "Gravewaker");
    let bear = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let skeleton = put(&mut game, P, "Reassembling Skeleton", Zone::Graveyard);
    game.state.players[P.index()].mana = [8; 6];
    activate(&mut game, gravewaker, Some(Target::Card(bear)));
    assert!(game.keywords(gravewaker).contains(Keywords::FLYING));
    activate(&mut game, skeleton, None);
    for card in [bear, skeleton] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
        assert!(game.object_view(card).tapped);
    }
}

#[test]
fn hostile_minotaur_and_volcanic_dragon_attack_on_their_own_entry_turn() {
    for (name, flying) in [("Hostile Minotaur", false), ("Volcanic Dragon", true)] {
        let mut game = scenario(P);
        let body = enters(&mut game, name);
        assert!(game.state.objects[body as usize].summoning_sick);
        assert_eq!(game.keywords(body).contains(Keywords::FLYING), flying);
        attack(&mut game, body);
        assert!(game.state.attackers.iter().any(|row| row.card == body));
    }
}

#[test]
fn lathliss_captures_dragons_including_kindred_and_only_creates_for_nontokens() {
    let mut game = scenario(P);
    let rider = enters(&mut game, "Kargan Dragonrider");
    assert!(!game.keywords(rider).contains(Keywords::FLYING));
    let lathliss = enters(&mut game, "Lathliss, Dragon Queen");
    assert!(game.keywords(rider).contains(Keywords::FLYING));
    assert_eq!(game.controlled_token_ids(P).count(), 0);
    let dragon = enters(&mut game, "Shivan Dragon");
    assert_eq!(game.controlled_token_ids(P).count(), 1);
    let token = game.controlled_token_ids(P).next().unwrap();
    assert_eq!(stats(&game, token), (5, 5));
    assert!(game.keywords(token).contains(Keywords::FLYING));

    let kindred = put(&mut game, P, "Boggart Mischief", Zone::Battlefield);
    let mut recipe = CopyRecipe::new(game.object_view(kindred).card);
    recipe.replacement_subtype = Some(CreatureType::from_name("Dragon").unwrap());
    let exact = game.object_ref(kindred);
    game.set_copy_recipe(exact, recipe);
    assert!(game.has_subtype(kindred, "Dragon") && !game.is_creature(kindred));
    activate(&mut game, lathliss, None);
    assert_eq!(stats(&game, dragon), (6, 5));
    assert_eq!(stats(&game, token), (6, 5));
    assert_eq!(stats(&game, rider), (2, 2));
    let zur = put(&mut game, P, "Zur, Eternal Schemer", Zone::Battlefield);
    let base = i128::from(game.object_mana_value(kindred));
    activate(&mut game, zur, Some(Target::Card(kindred)));
    assert_eq!(stats(&game, kindred), (base + 1, base));
    activate(&mut game, dragon, None);
    assert_eq!(stats(&game, dragon), (7, 5));
}

#[test]
fn canonical_shock_and_lightning_strike_deal_the_printed_amounts() {
    for (name, amount) in [("Shock", 2), ("Lightning Strike", 3)] {
        let mut game = scenario(P);
        cast_named(&mut game, name, Some(Target::Player(Q)));
        settle(&mut game);
        assert_eq!(game.state.players[Q.index()].life, 20 - amount);
    }
}

#[test]
fn murder_and_tectonic_rift_destroy_their_distinct_targets_and_rift_stops_ground_blocks() {
    let mut game = scenario(P);
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let ground = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let flying = put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
    let land = put(&mut game, Q, "Forest", Zone::Battlefield);
    let attacker = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    cast_named(&mut game, "Murder", Some(Target::Card(victim)));
    settle(&mut game);
    cast_named(&mut game, "Tectonic Rift", Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    attack(&mut game, attacker);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: ground,
            attacker,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: flying,
            attacker,
        },
    );
    act(&mut game, Action::FinishBlockers);
}

#[test]
fn skeleton_archer_and_viashino_pyromancer_distinguish_their_entry_targets() {
    let mut game = scenario(P);
    let body = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    cast_named(&mut game, "Skeleton Archer", None);
    pass_pair(&mut game);
    choose_target(&mut game, Target::Card(body));
    settle(&mut game);
    assert_eq!(game.object_view(body).damage, 1);
    cast_named(&mut game, "Viashino Pyromancer", None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(body),
        },
    );
    choose_target(&mut game, Target::Player(Q));
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn sure_strike_grants_power_and_first_strike_and_tormenting_voice_pays_the_discard() {
    let mut game = scenario(P);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    cast_named(&mut game, "Sure Strike", Some(Target::Card(bear)));
    settle(&mut game);
    assert_eq!(stats(&game, bear), (5, 2));
    assert!(game.keywords(bear).contains(Keywords::FIRST_STRIKE));
    let discard = put(&mut game, P, "Forest", Zone::Hand);
    let spell = put(&mut game, P, "Tormenting Voice", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    let object = game.object_ref(discard);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
}

#[test]
fn vampire_neonate_taps_and_drains_each_opponent_without_damage() {
    let mut game = scenario(P);
    let neonate = put(&mut game, P, "Vampire Neonate", Zone::Battlefield);
    activate(&mut game, neonate, None);
    assert!(game.object_view(neonate).tapped);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (21, 19)
    );
}

#[test]
fn volley_veteran_counts_its_current_goblins_including_the_source() {
    let mut game = scenario(P);
    put(&mut game, P, "Goblin Piker", Zone::Battlefield);
    let victim = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let source = cast_named(&mut game, "Volley Veteran", None);
    pass_pair(&mut game);
    choose_target(&mut game, Target::Card(victim));
    put(&mut game, P, "Goblin Piker", Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 3);
    assert_eq!(game.object_view(source).damage, 0);
}
