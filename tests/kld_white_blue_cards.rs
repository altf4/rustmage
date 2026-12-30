//! Played Kaladesh white and blue definitions.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const SERVO: Card = Card::from_catalogue_id(5487);
const THOPTER: Card = Card::from_catalogue_id(5266);
const ENERGY: PlayerCounterKind = PlayerCounterKind::Energy;

fn kld(game: &mut Game, owner: Player, name: &str, zone: Zone) -> CardId {
    spawn(game, owner, Card::from_name(name).unwrap(), zone)
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn select_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn resolved_spell(game: &mut Game, card: CardId, target: Option<Target>) {
    cast(game, card, target);
    settle(game);
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(game, activation(card, ability));
    if let Some(target) = target {
        select_target(game, target);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn optional(game: &mut Game, accept: bool) {
    act(game, Action::ChooseOptional { accept });
}

fn energy(game: &Game, seat: Player) -> u64 {
    game.state.players[seat.index()].player_counter(ENERGY)
}

fn begin_combat(game: &mut Game) {
    game.begin_step(Step::BeginCombat);
    passes(game);
    assert_eq!(game.state.pending, Pending::Attackers);
}

fn end_combat(game: &mut Game) {
    for _ in 0..12 {
        if game.state.step == Step::EndCombat {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::FinishBlockers)
        });
    }
    panic!("combat did not complete");
}

fn tokens(game: &Game, seat: Player, factory: Card) -> Vec<ObjectView> {
    game.controlled_token_ids(seat)
        .map(|id| game.object_view(id))
        .filter(|object| object.card == factory)
        .collect()
}

fn assert_factory(
    game: &Game,
    seat: Player,
    factory: Card,
    amount: usize,
    flying: bool,
    size: i128,
) {
    let produced = tokens(game, seat, factory);
    assert_eq!(produced.len(), amount);
    for token in produced {
        assert_eq!(
            token.kinds & (CREATURE_KIND | ARTIFACT_KIND),
            CREATURE_KIND | ARTIFACT_KIND
        );
        assert_eq!((token.power, token.toughness), (size, size));
        assert_eq!(token.colors, 0);
        assert_eq!(token.keywords.contains(Keywords::FLYING), flying);
        assert!(!token.tapped);
    }
}

#[test]
fn aerial_responder_flies_and_attacks_untapped_with_lifelink() {
    let mut game = scenario(P);
    let responder = kld(&mut game, P, "Aerial Responder", Zone::Battlefield);
    let ground = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&game, responder), (2, 3));
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: responder });
    act(&mut game, Action::FinishAttackers);
    assert!(!game.object_view(responder).tapped);
    passes(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: ground,
            attacker: responder,
        },
    );
    end_combat(&mut game);
    assert_eq!(game.state.players[P.index()].life, 22);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn fabrication_uses_printed_counts_and_both_branches_with_the_angels_anthem() {
    for (name, power, toughness, count, flying, anthem) in [
        ("Glint-Sleeve Artisan", 2, 2, 1, false, false),
        ("Propeller Pioneer", 2, 1, 1, true, false),
        ("Visionary Augmenter", 2, 1, 2, false, false),
        ("Angel of Invention", 2, 1, 2, true, true),
    ] {
        let mut game = scenario(P);
        let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let foe = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let id = kld(&mut game, P, name, Zone::Hand);
        cast(&mut game, id, None);
        passes(&mut game);
        let view = game.object_view(id);
        assert_eq!((view.power, view.toughness), (power, toughness));
        assert_eq!(view.keywords.contains(Keywords::FLYING), flying);
        assert_eq!(view.keywords.contains(Keywords::LIFELINK), anthem);
        assert_eq!(view.keywords.contains(Keywords::VIGILANCE), anthem);
        assert_eq!(stats(&game, own), if anthem { (3, 3) } else { (2, 2) });
        assert_eq!(stats(&game, foe), (2, 2));
        passes(&mut game);
        let mut take_counters = game.clone();
        optional(&mut take_counters, true);
        assert_eq!(take_counters.counter_count(id, CounterKind::PlusOne), count);
        assert!(tokens(&take_counters, P, SERVO).is_empty());
        optional(&mut game, false);
        assert_eq!(game.counter_count(id, CounterKind::PlusOne), 0);
        assert_factory(
            &game,
            P,
            SERVO,
            count as usize,
            false,
            if anthem { 2 } else { 1 },
        );
        if anthem {
            game.move_object(id, Zone::Graveyard);
            assert_eq!(stats(&game, own), (2, 2));
            assert_factory(&game, P, SERVO, count as usize, false, 1);
        }
    }
    let mut blocked = scenario(P);
    put(&mut blocked, Q, "Solemnity", Zone::Battlefield);
    let source = kld(&mut blocked, P, "Visionary Augmenter", Zone::Hand);
    resolved_spell(&mut blocked, source, None);
    assert_eq!(blocked.counter_count(source, CounterKind::PlusOne), 0);
    assert_factory(&blocked, P, SERVO, 2, false, 1);
}

#[test]
fn built_to_last_checks_artifact_before_granting_indestructible() {
    for (name, base, artifact) in [
        ("Ornithopter", (0, 2), true),
        ("Grizzly Bears", (2, 2), false),
    ] {
        let mut game = scenario(P);
        let subject = put(&mut game, P, name, Zone::Battlefield);
        let aid = kld(&mut game, P, "Built to Last", Zone::Hand);
        let murder = put(&mut game, Q, "Murder", Zone::Hand);
        resolved_spell(&mut game, aid, Some(Target::Card(subject)));
        assert_eq!(stats(&game, subject), (base.0 + 2, base.1 + 2));
        assert_eq!(
            game.keywords(subject).contains(Keywords::INDESTRUCTIBLE),
            artifact
        );
        act(&mut game, Action::Pass);
        resolved_spell(&mut game, murder, Some(Target::Card(subject)));
        assert_eq!(
            game.object_view(subject).zone,
            if artifact {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn cataclysm_keeps_a_multitype_card_twice_and_never_selects_a_land() {
    let mut game = scenario(P);
    let hulk = kld(&mut game, P, "Cataclysmic Gearhulk", Zone::Hand);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let unchosen = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let keep = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let lose = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let artifact_land = put(&mut game, Q, "Darksteel Citadel", Zone::Battlefield);
    cast(&mut game, hulk, None);
    passes(&mut game);
    assert_eq!(stats(&game, hulk), (4, 5));
    assert!(game.keywords(hulk).contains(Keywords::VIGILANCE));
    passes(&mut game);
    let choose_object = |game: &Game, id| Action::ChooseEffectObject {
        object: game.object_ref(id),
    };
    let hulk_pick = choose_object(&game, hulk);
    act(&mut game, hulk_pick.clone());
    act(&mut game, hulk_pick);
    assert_eq!(game.actor(), Some(Q));
    let reject_land = choose_object(&game, artifact_land);
    reject(&mut game, reject_land);
    let keep_choice = choose_object(&game, keep);
    act(&mut game, keep_choice);
    for id in [own, unchosen, lose] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    for id in [hulk, keep, artifact_land] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
}

#[test]
fn exhibition_and_aviator_create_their_exact_distinct_token_factories() {
    let mut game = scenario(P);
    let exhibition = kld(&mut game, P, "Servo Exhibition", Zone::Hand);
    resolved_spell(&mut game, exhibition, None);
    assert_factory(&game, P, SERVO, 2, false, 1);
    let aviator = kld(&mut game, P, "Experimental Aviator", Zone::Hand);
    resolved_spell(&mut game, aviator, None);
    assert_eq!(stats(&game, aviator), (0, 3));
    assert!(game.keywords(aviator).contains(Keywords::FLYING));
    assert_factory(&game, P, THOPTER, 2, true, 1);
}

#[test]
fn fairgrounds_warden_exiles_only_an_enemy_creature_until_exact_departure() {
    let mut game = scenario(P);
    let source = kld(&mut game, P, "Fairgrounds Warden", Zone::Hand);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let rock = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    let burn = put(&mut game, Q, "Lightning Bolt", Zone::Hand);
    cast(&mut game, source, None);
    passes(&mut game);
    assert_eq!(stats(&game, source), (1, 3));
    for id in [ally, rock] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    select_target(&mut game, Target::Card(victim));
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Exile);
    act(&mut game, Action::Pass);
    resolved_spell(&mut game, burn, Some(Target::Card(source)));
    assert_eq!(game.object_view(victim).zone, Zone::Battlefield);
    assert_eq!(game.object_view(victim).controller, Q);
}

#[test]
fn long_finned_skywhale_blocks_only_a_flying_attacker() {
    let mut game = scenario(Q);
    let whale = kld(&mut game, P, "Long-Finned Skywhale", Zone::Battlefield);
    let ground = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let flying = put(&mut game, Q, "Wind Drake", Zone::Battlefield);
    assert_eq!(stats(&game, whale), (4, 3));
    assert!(game.keywords(whale).contains(Keywords::FLYING));
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: ground });
    act(&mut game, Action::Attack { card: flying });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: whale,
            attacker: ground,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: whale,
            attacker: flying,
        },
    );
    act(&mut game, Action::FinishBlockers);
    end_combat(&mut game);
    assert_eq!(game.object_view(flying).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 18);
}

#[test]
fn master_trinketeer_pumps_both_friendly_types_and_pays_to_make_servos() {
    let mut game = scenario(P);
    let trinketeer = kld(&mut game, P, "Master Trinketeer", Zone::Hand);
    game.create_tokens(P, THOPTER, 1, false);
    game.create_tokens(Q, SERVO, 1, false);
    let unrelated = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    resolved_spell(&mut game, trinketeer, None);
    assert_eq!(stats(&game, trinketeer), (3, 2));
    assert_eq!(stats(&game, unrelated), (2, 2));
    assert_factory(&game, P, THOPTER, 1, true, 2);
    assert_factory(&game, Q, SERVO, 1, false, 1);
    game.state.players[P.index()].mana = [1, 0, 0, 0, 0, 3];
    activate(&mut game, trinketeer, 0, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    assert!(!game.object_view(trinketeer).tapped);
    assert_factory(&game, P, SERVO, 1, false, 2);
}

#[test]
fn refurbish_returns_only_an_artifact_from_its_controllers_graveyard() {
    let mut game = scenario(P);
    let refurbish = kld(&mut game, P, "Refurbish", Zone::Hand);
    let artifact = put(&mut game, P, "Irontread Crusher", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Mind Stone", Zone::Graveyard);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: refurbish });
    for id in [foreign, creature] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    select_target(&mut game, Target::Card(artifact));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(game.object_view(artifact).controller, P);
    assert_eq!(game.current_kinds(artifact), ARTIFACT_KIND);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
}

#[test]
fn trusty_companion_needs_a_second_attacker_and_keeps_vigilance() {
    let mut game = scenario(P);
    let companion = kld(&mut game, P, "Trusty Companion", Zone::Battlefield);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&game, companion), (3, 2));
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: companion });
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: ally });
    act(&mut game, Action::FinishAttackers);
    assert!(!game.object_view(companion).tapped);
    assert!(game.object_view(ally).tapped);
}

#[test]
fn wispweaver_offers_an_exact_blink_and_returns_the_creature_to_its_owner() {
    let mut game = scenario(P);
    let angel = kld(&mut game, P, "Wispweaver Angel", Zone::Hand);
    let victim = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[victim as usize].controller = P;
    let opponent = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let original = game.object_ref(victim);
    cast(&mut game, angel, None);
    passes(&mut game);
    assert_eq!(stats(&game, angel), (4, 4));
    assert!(game.keywords(angel).contains(Keywords::FLYING));
    for id in [angel, opponent] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    select_target(&mut game, Target::Card(victim));
    passes(&mut game);
    let mut declined = game.clone();
    optional(&mut declined, false);
    assert_eq!(declined.object_ref(victim), original);
    optional(&mut game, true);
    assert_eq!(game.object_view(victim).zone, Zone::Battlefield);
    assert_eq!(game.object_view(victim).controller, Q);
    assert_ne!(game.object_ref(victim), original);
}
