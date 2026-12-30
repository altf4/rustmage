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

fn crew(game: &mut Game, vehicle: CardId, pilot: CardId) {
    act(game, activation(vehicle, 0));
    let object = game.object_ref(pilot);
    act(game, Action::ChooseCrewer { object });
    act(game, Action::FinishCrew);
    settle(game);
}

#[test]
fn aether_meltdown_flashes_onto_an_uncrewed_vehicle_and_modifies_its_live_power() {
    let mut game = scenario(Q);
    let vehicle = put(&mut game, Q, "Irontread Crusher", Zone::Battlefield);
    let pilot = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let rock = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    let aura = kld(&mut game, P, "Aether Meltdown", Zone::Hand);
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: aura });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(rock),
        },
    );
    select_target(&mut game, Target::Card(vehicle));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(energy(&game, P), 2);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(vehicle))
    );
    assert_eq!(game.current_kinds(vehicle), ARTIFACT_KIND);
    crew(&mut game, vehicle, pilot);
    assert_eq!(stats(&game, vehicle), (2, 6));
}

#[test]
fn aether_theorist_pays_one_and_taps_for_private_scry_without_drawing() {
    let mut game = scenario(P);
    let theorist = kld(&mut game, P, "Aether Theorist", Zone::Hand);
    let top = put(&mut game, P, "Lightning Bolt", Zone::Library);
    resolved_spell(&mut game, theorist, None);
    assert_eq!(stats(&game, theorist), (1, 3));
    assert_eq!(energy(&game, P), 3);
    reject(&mut game, activation(theorist, 0));
    game.state.objects[theorist as usize].summoning_sick = false;
    activate(&mut game, theorist, 0, None);
    assert!(game.object_view(theorist).tapped);
    assert_eq!(energy(&game, P), 2);
    passes(&mut game);
    assert_eq!(game.observe(P).library_choice.unwrap().remaining[0].id, top);
    assert!(game.observe(Q).library_choice.is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(game.state.players[P.index()].library[0], top);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
}

#[test]
fn aethersquall_ancient_earns_energy_only_on_its_upkeep_and_bounces_other_creatures() {
    let mut game = scenario(P);
    let ancient = kld(&mut game, P, "Aethersquall Ancient", Zone::Battlefield);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, Q, "Forest", Zone::Battlefield);
    assert_eq!(stats(&game, ancient), (6, 6));
    assert!(game.keywords(ancient).contains(Keywords::FLYING));
    game.state.players[P.index()].add_player_counter(ENERGY, 5);

    let mut opposing = game.clone();
    opposing.state.active = Q;
    opposing.begin_step(Step::Upkeep);
    opposing.prepare_triggers();
    settle(&mut opposing);
    assert_eq!(energy(&opposing, P), 5);
    reject(&mut game, activation(ancient, 0));
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(energy(&game, P), 8);
    reject(&mut game, activation(ancient, 0));
    game.begin_step(Step::Main1);
    activate(&mut game, ancient, 0, None);
    settle(&mut game);
    assert_eq!(energy(&game, P), 0);
    assert_eq!(game.object_view(ancient).zone, Zone::Battlefield);
    assert_eq!(game.object_view(ally).zone, Zone::Hand);
    assert_eq!(game.object_view(foe).zone, Zone::Hand);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
}

#[test]
fn aetherstorm_roc_counts_own_creatures_and_can_attack_with_zero_targets() {
    let mut game = scenario(P);
    let roc = kld(&mut game, P, "Aetherstorm Roc", Zone::Hand);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let foe = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    resolved_spell(&mut game, roc, None);
    assert_eq!(stats(&game, roc), (3, 3));
    assert!(game.keywords(roc).contains(Keywords::FLYING));
    assert_eq!(energy(&game, P), 1);
    resolved_spell(&mut game, ally, None);
    game.create_tokens(Q, SERVO, 1, false);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(energy(&game, P), 2);
    game.state.objects[roc as usize].summoning_sick = false;
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: roc });
    act(&mut game, Action::FinishAttackers);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    let mut zero = game.clone();
    act(&mut zero, Action::FinishTargets);
    passes(&mut zero);
    optional(&mut zero, true);
    assert_eq!(zero.counter_count(roc, CounterKind::PlusOne), 1);
    assert!(!zero.object_view(foe).tapped);
    select_target(&mut game, Target::Card(foe));
    passes(&mut game);
    optional(&mut game, true);
    assert_eq!(energy(&game, P), 0);
    assert_eq!(game.counter_count(roc, CounterKind::PlusOne), 1);
    assert!(game.object_view(foe).tapped);
}

#[test]
fn confiscation_gains_energy_before_charging_the_targets_actual_mana_value() {
    let mut game = scenario(P);
    let spell = kld(&mut game, P, "Confiscation Coup", Zone::Hand);
    let target = put(&mut game, Q, "Irontread Crusher", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Card(target)));
    passes(&mut game);
    assert_eq!(energy(&game, P), 4);
    let mut decline = game.clone();
    optional(&mut decline, false);
    assert_eq!(decline.object_view(target).controller, Q);
    assert_eq!(energy(&decline, P), 4);
    optional(&mut game, true);
    assert_eq!(game.object_view(target).controller, P);
    assert_eq!(energy(&game, P), 0);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);

    let mut zero = scenario(P);
    put(&mut zero, Q, "Solemnity", Zone::Battlefield);
    let spell = kld(&mut zero, P, "Confiscation Coup", Zone::Hand);
    let target = put(&mut zero, Q, "Ornithopter", Zone::Battlefield);
    cast(&mut zero, spell, Some(Target::Card(target)));
    passes(&mut zero);
    optional(&mut zero, true);
    assert_eq!(energy(&zero, P), 0);
    assert_eq!(zero.object_view(target).controller, P);
}

#[test]
fn white_attack_energy_targets_another_actual_attacker_and_can_be_declined() {
    for (name, base, bonus) in [
        ("Consul's Shieldguard", (3, 4), Keywords::INDESTRUCTIBLE),
        ("Eddytrail Hawk", (1, 2), Keywords::FLYING),
    ] {
        let mut game = scenario(P);
        let source = kld(&mut game, P, name, Zone::Hand);
        let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let passive = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        resolved_spell(&mut game, source, None);
        assert_eq!(stats(&game, source), base);
        assert_eq!(
            game.keywords(source).contains(Keywords::FLYING),
            name == "Eddytrail Hawk"
        );
        assert_eq!(energy(&game, P), 2);
        game.state.objects[source as usize].summoning_sick = false;
        begin_combat(&mut game);
        act(&mut game, Action::Attack { card: source });
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
        for id in [source, passive] {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
        }
        select_target(&mut game, Target::Card(attacker));
        passes(&mut game);
        let mut decline = game.clone();
        optional(&mut decline, false);
        assert_eq!(energy(&decline, P), 2);
        assert!(!decline.keywords(attacker).contains(bonus));
        optional(&mut game, true);
        assert_eq!(energy(&game, P), 1);
        assert!(game.keywords(attacker).contains(bonus));
        assert!(!game.keywords(passive).contains(bonus));
    }
}

#[test]
fn consulate_surveillance_pays_two_and_shields_its_controller_from_the_exact_source() {
    let mut game = scenario(P);
    let surveillance = kld(&mut game, P, "Consulate Surveillance", Zone::Hand);
    let chosen = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    resolved_spell(&mut game, surveillance, None);
    assert_eq!(energy(&game, P), 4);
    activate(&mut game, surveillance, 0, None);
    assert_eq!(energy(&game, P), 2);
    passes(&mut game);
    let exact = game.object_ref(chosen);
    assert!(
        game.observe(P)
            .damage_source_choice
            .unwrap()
            .candidates
            .contains(&exact)
    );
    assert!(game.observe(Q).damage_source_choice.is_none());
    act(&mut game, Action::ChooseDamageSource { source: exact });
    let hit = |game: &mut Game, dealer, player| {
        let source = game.damage_source(dealer);
        game.apply_damage_batch(&[DamageEvent {
            source,
            target: Target::Player(player),
            combat: false,
            preventable: true,
            amount: 2,
        }]);
        assert!(!game.advance_replacements(false));
    };
    hit(&mut game, chosen, P);
    hit(&mut game, chosen, P);
    hit(&mut game, chosen, Q);
    hit(&mut game, other, P);
    assert_eq!(game.state.players[P.index()].life, 18);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn era_innovation_triggers_once_per_artifact_or_artificer_and_sacrifices_for_draw() {
    let mut game = scenario(P);
    let era = kld(&mut game, P, "Era of Innovation", Zone::Hand);
    resolved_spell(&mut game, era, None);
    let bears = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    resolved_spell(&mut game, bears, None);
    assert_eq!(energy(&game, P), 0);
    for name in ["Mind Stone", "Master Trinketeer", "Etherium Sculptor"] {
        let entrant = kld(&mut game, P, name, Zone::Hand);
        cast(&mut game, entrant, None);
        passes(&mut game);
        assert_eq!(game.state.stack.len(), 1, "one trigger from {name}");
        passes(&mut game);
        let mut declined = game.clone();
        act(&mut declined, Action::DeclineEffectPayment);
        assert_eq!(energy(&declined, P), energy(&game, P));
        choose(&mut game, |action| {
            matches!(action, Action::PayResolutionMana { .. })
        });
    }
    assert_eq!(energy(&game, P), 6);
    activate(&mut game, era, 0, None);
    assert_eq!(game.object_view(era).zone, Zone::Graveyard);
    assert_eq!(energy(&game, P), 0);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 3);
}

#[test]
fn gearshift_ace_grants_first_strike_only_to_the_vehicle_it_actually_crews() {
    let mut game = scenario(P);
    let pilot = kld(&mut game, P, "Gearshift Ace", Zone::Battlefield);
    let vehicle = put(&mut game, P, "Mobile Garrison", Zone::Battlefield);
    let other = put(&mut game, P, "Mobile Garrison", Zone::Battlefield);
    assert_eq!(stats(&game, pilot), (2, 1));
    assert!(game.keywords(pilot).contains(Keywords::FIRST_STRIKE));
    crew(&mut game, vehicle, pilot);
    assert!(game.object_view(pilot).tapped);
    assert_eq!(game.current_kinds(vehicle), ARTIFACT_KIND | CREATURE_KIND);
    assert!(game.keywords(vehicle).contains(Keywords::FIRST_STRIKE));
    assert!(!game.keywords(other).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn hightide_hermit_keeps_defender_but_can_attack_after_its_payment() {
    let mut game = scenario(P);
    let hermit = kld(&mut game, P, "Hightide Hermit", Zone::Hand);
    resolved_spell(&mut game, hermit, None);
    assert_eq!(stats(&game, hermit), (4, 4));
    assert_eq!(energy(&game, P), 4);
    game.state.objects[hermit as usize].summoning_sick = false;
    let mut no_payment = game.clone();
    begin_combat(&mut no_payment);
    reject(&mut no_payment, Action::Attack { card: hermit });
    activate(&mut game, hermit, 0, None);
    settle(&mut game);
    assert_eq!(energy(&game, P), 2);
    assert!(game.keywords(hermit).contains(Keywords::DEFENDER));
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: hermit });
    act(&mut game, Action::FinishAttackers);
}

#[test]
fn janjeet_and_minister_have_exact_tap_energy_costs_and_target_roles() {
    for tapped in [false, true] {
        let mut game = scenario(P);
        let sentry = kld(&mut game, P, "Janjeet Sentry", Zone::Hand);
        let artifact = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
        game.state.objects[artifact as usize].tapped = tapped;
        resolved_spell(&mut game, sentry, None);
        assert_eq!(stats(&game, sentry), (2, 3));
        assert_eq!(energy(&game, P), 2);
        game.state.objects[sentry as usize].summoning_sick = false;
        activate(&mut game, sentry, 0, Some(Target::Card(artifact)));
        passes(&mut game);
        let mut decline = game.clone();
        optional(&mut decline, false);
        assert_eq!(decline.object_view(artifact).tapped, tapped);
        assert_eq!(energy(&decline, P), 0);
        assert!(decline.object_view(sentry).tapped);
        optional(&mut game, true);
        assert_eq!(game.object_view(artifact).tapped, !tapped);
    }
    for victim in [P, Q] {
        let mut game = scenario(P);
        let minister = kld(&mut game, P, "Minister of Inquiries", Zone::Hand);
        resolved_spell(&mut game, minister, None);
        assert_eq!(stats(&game, minister), (1, 2));
        assert_eq!(energy(&game, P), 2);
        reject(&mut game, activation(minister, 0));
        game.state.objects[minister as usize].summoning_sick = false;
        let original = game.state.players[victim.index()].library.len();
        activate(&mut game, minister, 0, Some(Target::Player(victim)));
        settle(&mut game);
        assert!(game.object_view(minister).tapped);
        assert_eq!(energy(&game, P), 1);
        assert_eq!(
            game.state.players[victim.index()].library.len(),
            original - 3
        );
        assert_eq!(game.state.players[victim.index()].cards_drawn_this_turn, 0);
    }
}

#[test]
fn thriving_creatures_can_decline_or_pay_to_grow_only_on_their_attack() {
    for (name, base) in [("Thriving Ibex", (2, 4)), ("Thriving Turtle", (0, 3))] {
        let mut game = scenario(P);
        let source = kld(&mut game, P, name, Zone::Hand);
        resolved_spell(&mut game, source, None);
        assert_eq!(stats(&game, source), base);
        assert_eq!(energy(&game, P), 2);
        game.state.objects[source as usize].summoning_sick = false;
        begin_combat(&mut game);
        act(&mut game, Action::Attack { card: source });
        act(&mut game, Action::FinishAttackers);
        passes(&mut game);
        let mut decline = game.clone();
        optional(&mut decline, false);
        assert_eq!(decline.counter_count(source, CounterKind::PlusOne), 0);
        assert_eq!(energy(&decline, P), 2);
        optional(&mut game, true);
        assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);
        assert_eq!(energy(&game, P), 0);
    }
}

#[test]
fn toolcraft_checks_artifacts_at_combat_onset_and_again_for_first_strike() {
    for artifacts in [0, 1, 3] {
        let mut game = scenario(P);
        let source = kld(&mut game, P, "Toolcraft Exemplar", Zone::Battlefield);
        for _ in 0..artifacts {
            put(&mut game, P, "Mind Stone", Zone::Battlefield);
        }
        put(&mut game, Q, "Mind Stone", Zone::Battlefield);
        game.begin_step(Step::BeginCombat);
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), usize::from(artifacts > 0));
        if artifacts > 0 {
            passes(&mut game);
        }
        assert_eq!(
            stats(&game, source),
            if artifacts == 0 { (1, 1) } else { (3, 2) }
        );
        assert_eq!(
            game.keywords(source).contains(Keywords::FIRST_STRIKE),
            artifacts >= 3
        );
    }
}
