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
        act(&mut declined, Action::DeclineResolutionMana);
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

#[test]
fn captured_by_consulate_redirects_the_actual_opposing_spell_and_stops_attacking() {
    let mut game = scenario(P);
    let aura = kld(&mut game, P, "Captured by the Consulate", Zone::Hand);
    let enchanted = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let shock = put(&mut game, Q, "Shock", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: aura });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    select_target(&mut game, Target::Card(enchanted));
    pay(&mut game);
    settle(&mut game);
    let mut attack_path = game.clone();
    attack_path.state.active = Q;
    begin_combat(&mut attack_path);
    reject(&mut attack_path, Action::Attack { card: enchanted });

    act(&mut game, Action::Pass);
    cast(&mut game, shock, Some(Target::Card(ally)));
    assert_eq!(game.state.stack.len(), 2);
    passes(&mut game);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(
        game.state.stack[0].targets[0].object,
        Some(game.object_ref(enchanted))
    );
    settle(&mut game);
    assert_eq!(game.object_view(enchanted).damage, 2);
    assert_eq!(game.object_view(ally).damage, 0);
}

#[test]
fn ceremonious_rejection_accepts_only_a_colorless_spell() {
    for (name, colorless) in [("Mind Stone", true), ("Grizzly Bears", false)] {
        let mut game = scenario(Q);
        let spell = put(&mut game, Q, name, Zone::Hand);
        let rejection = kld(&mut game, P, "Ceremonious Rejection", Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        if colorless {
            resolved_spell(&mut game, rejection, Some(Target::Spell(spell)));
            assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
        } else {
            reject(&mut game, Action::AnnounceCast { card: rejection });
            assert_eq!(game.object_view(spell).zone, Zone::Stack);
        }
    }
}

#[test]
fn disappearing_act_returns_a_controlled_permanent_as_its_cast_cost() {
    let mut game = scenario(Q);
    let shock = put(&mut game, Q, "Shock", Zone::Hand);
    let counter = kld(&mut game, P, "Disappearing Act", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(P)));
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: counter });

    let stolen = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    game.state.objects[stolen as usize].controller = P;
    let foreign = put(&mut game, Q, "Forest", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: counter });
    for _ in 0..3 {
        let target = Action::ChooseTarget {
            target: Target::Spell(shock),
        };
        let menu = game.legal_actions();
        if menu.contains(&target) {
            act(&mut game, target);
        } else if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        } else {
            let wrong = Action::ChooseAdditionalCost {
                object: game.object_ref(foreign),
            };
            reject(&mut game, wrong);
            let object = game.object_ref(stolen);
            act(&mut game, Action::ChooseAdditionalCost { object });
        }
        if game.state.pending == Pending::Priority {
            break;
        }
    }
    assert_eq!(game.object_view(stolen).zone, Zone::Hand);
    assert_eq!(game.object_view(stolen).controller, Q);
    settle(&mut game);
    assert_eq!(game.object_view(shock).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 20);
}

#[test]
fn dovins_loyalty_abilities_lock_one_source_draw_and_create_the_exact_untap_emblem() {
    let mut game = scenario(P);
    let dovin = kld(&mut game, P, "Dovin Baan", Zone::Hand);
    let target = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);
    let other = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);
    resolved_spell(&mut game, dovin, None);
    assert_eq!(game.counter_count(dovin, CounterKind::Loyalty), 3);

    let mut draw = game.clone();
    activate(&mut draw, dovin, 1, None);
    settle(&mut draw);
    assert_eq!(draw.state.players[P.index()].life, 22);
    assert_eq!(draw.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(draw.counter_count(dovin, CounterKind::Loyalty), 2);

    let mut lock = game.clone();
    activate(&mut lock, dovin, 0, Some(Target::Card(target)));
    settle(&mut lock);
    assert_eq!(stats(&lock, target), (-2, 1));
    assert_eq!(stats(&lock, other), (1, 1));
    assert_eq!(lock.counter_count(dovin, CounterKind::Loyalty), 4);
    act(&mut lock, Action::Pass);
    let mana = |card| Action::ActivateMana {
        card,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: [0, 0, 0, 0, 1, 0],
    };
    reject(&mut lock, mana(target));
    act(&mut lock, mana(other));

    game.add_counter(dovin, CounterKind::Loyalty, 4);
    activate(&mut game, dovin, 2, None);
    settle(&mut game);
    assert!(game.observe(P).objects.iter().any(|object| {
        object.card == Card::from_catalogue_id(17853) && object.zone == Zone::Command
    }));
    let lands = [
        put(&mut game, Q, "Island", Zone::Battlefield),
        put(&mut game, Q, "Plains", Zone::Battlefield),
        put(&mut game, Q, "Forest", Zone::Battlefield),
    ];
    for card in lands {
        game.state.objects[card as usize].tapped = true;
    }
    game.begin_step(Step::End);
    for _ in 0..12 {
        if game.state.active == Q && game.state.step == Step::Untap {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.step, Step::Untap);
    assert_eq!(game.actor(), Some(Q));
    for card in [lands[2], lands[0]] {
        let object = game.object_ref(card);
        act(&mut game, Action::ChooseEffectObject { object });
    }
    assert!(!game.object_view(lands[2]).tapped);
    assert!(!game.object_view(lands[0]).tapped);
    assert!(game.object_view(lands[1]).tapped);
}

#[test]
fn glimmer_scries_privately_before_drawing_two_and_granting_energy() {
    let mut game = scenario(P);
    let spell = kld(&mut game, P, "Glimmer of Genius", Zone::Hand);
    let third = put(&mut game, P, "Mountain", Zone::Library);
    let keep = put(&mut game, P, "Plains", Zone::Library);
    let bottom = put(&mut game, P, "Island", Zone::Library);
    cast(&mut game, spell, None);
    passes(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
    assert_eq!(energy(&game, P), 0);
    let selection = game.observe(P).library_choice.unwrap();
    assert_eq!(
        selection
            .remaining
            .iter()
            .map(|object| object.id)
            .collect::<Vec<_>>(),
        [bottom, keep]
    );
    assert!(game.observe(Q).library_choice.is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: bottom,
            destination: LibraryDestination::Bottom,
        },
    );
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: keep,
            destination: LibraryDestination::Top,
        },
    );
    assert_eq!(game.object_view(keep).zone, Zone::Hand);
    assert_eq!(game.object_view(third).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
    assert_eq!(energy(&game, P), 2);
}

#[test]
fn glint_nest_crane_privately_looks_at_four_and_only_reveals_the_chosen_artifact() {
    let mut game = scenario(P);
    let bird = kld(&mut game, P, "Glint-Nest Crane", Zone::Hand);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let artifact = put(&mut game, P, "Mind Stone", Zone::Library);
    let land = put(&mut game, P, "Island", Zone::Library);
    let instant = put(&mut game, P, "Shock", Zone::Library);
    cast(&mut game, bird, None);
    passes(&mut game);
    assert_eq!(stats(&game, bird), (1, 3));
    assert!(game.keywords(bird).contains(Keywords::FLYING));
    passes(&mut game);
    let selection = game.observe(P).library_selection.unwrap();
    assert_eq!(
        selection
            .remaining
            .iter()
            .map(|object| object.id)
            .collect::<Vec<_>>(),
        [instant, land, artifact, creature]
    );
    assert!(game.observe(Q).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: creature });
    act(&mut game, Action::SelectLibrary { card: artifact });
    act(&mut game, Action::FinishLibrarySelection);
    for card in [creature, instant, land] {
        if game
            .legal_actions()
            .contains(&Action::OrderLibraryBottom { card })
        {
            act(&mut game, Action::OrderLibraryBottom { card });
        }
    }
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Hand);
    assert!(
        game.observe(Q)
            .known_hand
            .contains(&game.object_ref(artifact))
    );
    for card in [creature, instant, land] {
        assert_eq!(game.object_view(card).zone, Zone::Library);
        assert!(!game.observe(Q).known_hand.contains(&game.object_ref(card)));
    }
}

fn choose_spell_mode(game: &mut Game, spell: CardId, mode: u16) {
    act(game, Action::AnnounceCast { card: spell });
    act(game, Action::ChooseMode { mode });
}

#[test]
fn insidious_will_counters_retargets_and_copies_using_three_distinct_modes() {
    for mode in 0..3 {
        let mut game = scenario(Q);
        let will = kld(&mut game, P, "Insidious Will", Zone::Hand);
        let burn = put(&mut game, Q, "Shock", Zone::Hand);
        cast(&mut game, burn, Some(Target::Player(P)));
        act(&mut game, Action::Pass);
        choose_spell_mode(&mut game, will, mode);
        select_target(&mut game, Target::Spell(burn));
        pay(&mut game);
        passes(&mut game);
        if mode != 0 {
            assert!(matches!(game.state.pending, Pending::Retarget { .. }));
            act(
                &mut game,
                Action::SetStackTarget {
                    index: 0,
                    target: Target::Player(Q),
                },
            );
            act(&mut game, Action::FinishStackTargets);
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[P.index()].life,
            if mode == 2 { 18 } else { 20 }
        );
        assert_eq!(
            game.state.players[Q.index()].life,
            if mode == 0 { 20 } else { 18 }
        );
        assert_eq!(game.object_view(burn).zone, Zone::Graveyard);
    }
}

#[test]
fn metallurgic_summonings_uses_cast_mana_value_and_exiles_itself_at_six_artifacts() {
    let mut game = scenario(P);
    let source = kld(&mut game, P, "Metallurgic Summonings", Zone::Hand);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let growth = put(&mut game, P, "Giant Growth", Zone::Hand);
    let sorcery = put(&mut game, P, "Divination", Zone::Graveyard);
    let untouched = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    resolved_spell(&mut game, source, None);
    resolved_spell(&mut game, growth, Some(Target::Card(bear)));
    assert_factory(&game, P, Card::from_catalogue_id(17851), 1, false, 1);
    for _ in 0..4 {
        put(&mut game, P, "Mind Stone", Zone::Battlefield);
    }
    put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    reject(&mut game, activation(source, 0));
    put(&mut game, P, "Mind Stone", Zone::Battlefield);
    activate(&mut game, source, 0, None);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.object_view(growth).zone, Zone::Hand);
    assert_eq!(game.object_view(sorcery).zone, Zone::Hand);
    assert_eq!(game.object_view(untouched).zone, Zone::Graveyard);
}

#[test]
fn padeem_grants_hexproof_only_to_friendly_artifacts_and_draws_on_a_tie() {
    let mut game = scenario(P);
    let padeem = kld(
        &mut game,
        P,
        "Padeem, Consul of Innovation",
        Zone::Battlefield,
    );
    let own = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let other = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    assert_eq!(stats(&game, padeem), (1, 4));
    assert!(game.keywords(own).contains(Keywords::HEXPROOF));
    assert!(!game.keywords(other).contains(Keywords::HEXPROOF));
    assert!(!game.keywords(padeem).contains(Keywords::HEXPROOF));

    let mut behind = game.clone();
    put(&mut behind, Q, "Irontread Crusher", Zone::Battlefield);
    behind.begin_step(Step::Upkeep);
    behind.prepare_triggers();
    assert!(behind.state.stack.is_empty());

    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    let mut removed = game.clone();
    removed.move_object(own, Zone::Graveyard);
    settle(&mut removed);
    assert_eq!(removed.state.players[P.index()].cards_drawn_this_turn, 0);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn paradoxical_outcome_returns_foreign_cards_but_draws_only_for_own_arrivals() {
    let mut game = scenario(P);
    let spell = kld(&mut game, P, "Paradoxical Outcome", Zone::Hand);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.state.objects[foreign as usize].controller = P;
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    game.create_tokens(P, SERVO, 1, false);
    let token = tokens(&game, P, SERVO)[0].id;
    let drawn = put(&mut game, P, "Mountain", Zone::Library);
    let mut no_targets = game.clone();
    resolved_spell(&mut no_targets, spell, None);
    assert_eq!(no_targets.state.players[P.index()].cards_drawn_this_turn, 0);

    act(&mut game, Action::AnnounceCast { card: spell });
    for id in [land, token] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    for id in [own, foreign] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.object_view(foreign).zone, Zone::Hand);
    assert_eq!(game.object_view(foreign).controller, Q);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
    assert!(!game.observe(Q).known_hand.contains(&game.object_ref(drawn)));
}

#[test]
fn revoke_privileges_blocks_combat_and_crew_but_keeps_activated_abilities() {
    let mut game = scenario(P);
    let revoke = kld(&mut game, P, "Revoke Privileges", Zone::Hand);
    let restricted = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let vehicle = put(&mut game, P, "Mobile Garrison", Zone::Battlefield);
    resolved_spell(&mut game, revoke, Some(Target::Card(restricted)));
    assert!(
        game.legal_actions().iter().any(
            |action| matches!(action, Action::ActivateMana { card, .. } if *card == restricted)
        )
    );
    let mut attack_path = game.clone();
    begin_combat(&mut attack_path);
    reject(&mut attack_path, Action::Attack { card: restricted });
    let mut defend_path = game.clone();
    defend_path.state.active = Q;
    begin_combat(&mut defend_path);
    act(&mut defend_path, Action::Attack { card: foe });
    act(&mut defend_path, Action::FinishAttackers);
    passes(&mut defend_path);
    reject(
        &mut defend_path,
        Action::Block {
            blocker: restricted,
            attacker: foe,
        },
    );

    act(&mut game, activation(vehicle, 0));
    let banned = game.object_ref(restricted);
    reject(&mut game, Action::ChooseCrewer { object: banned });
    let legal = game.object_ref(ally);
    act(&mut game, Action::ChooseCrewer { object: legal });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert!(game.object_view(ally).tapped);
    assert!(!game.object_view(restricted).tapped);
}

#[test]
fn saheelis_artistry_can_copy_the_same_artifact_creature_in_both_groups() {
    for (mode, same) in [(0, false), (1, false), (2, false), (2, true)] {
        let mut game = scenario(P);
        let spell = kld(&mut game, P, "Saheeli's Artistry", Zone::Hand);
        let artifact = put(&mut game, Q, "Ornithopter", Zone::Battlefield);
        let creature = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        game.add_counter(creature, CounterKind::PlusOne, 1);
        choose_spell_mode(&mut game, spell, mode);
        let selected_creature = if same { artifact } else { creature };
        for card in match mode {
            0 => vec![artifact],
            1 => vec![selected_creature],
            _ => vec![artifact, selected_creature],
        } {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
        }
        pay(&mut game);
        settle(&mut game);
        let copies: Vec<_> = game
            .controlled_token_ids(P)
            .map(|id| game.object_view(id))
            .collect();
        assert_eq!(copies.len(), if mode == 2 { 2 } else { 1 });
        assert!(copies.iter().all(|token| token.kinds & ARTIFACT_KIND != 0));
        if mode != 0 && !same {
            let copied = copies
                .iter()
                .find(|token| token.name == "Grizzly Bears")
                .unwrap();
            assert_eq!((copied.power, copied.toughness), (2, 2));
            assert_eq!(copied.kinds, ARTIFACT_KIND | CREATURE_KIND);
        }
    }
}

#[test]
fn shrewd_negotiation_exchanges_only_if_both_original_targets_survive() {
    let mut game = scenario(P);
    let trade = kld(&mut game, P, "Shrewd Negotiation", Zone::Hand);
    let own = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let foe = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let destroy = put(&mut game, Q, "Naturalize", Zone::Hand);
    announce(&mut game, trade, &[Target::Card(own), Target::Card(foe)]);
    let mut lost = game.clone();
    act(&mut lost, Action::Pass);
    resolved_spell(&mut lost, destroy, Some(Target::Card(own)));
    assert_eq!(lost.object_view(foe).controller, Q);
    settle(&mut game);
    assert_eq!(game.object_view(own).controller, Q);
    assert_eq!(game.object_view(foe).controller, P);
}

#[test]
fn torrential_gearhulk_recasts_only_an_own_instant_and_exiles_the_result() {
    let mut game = scenario(Q);
    let gearhulk = kld(&mut game, P, "Torrential Gearhulk", Zone::Hand);
    let instant = put(&mut game, P, "Shock", Zone::Graveyard);
    let sorcery = put(&mut game, P, "Divination", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Opt", Zone::Graveyard);
    act(&mut game, Action::Pass);
    cast(&mut game, gearhulk, None);
    passes(&mut game);
    assert_eq!(stats(&game, gearhulk), (5, 6));
    for card in [sorcery, foreign] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    select_target(&mut game, Target::Card(instant));
    passes(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    assert_eq!(decline.object_view(instant).zone, Zone::Graveyard);
    let before = game.state.players[P.index()].mana;
    let object = game.object_ref(instant);
    act(
        &mut game,
        Action::CastFreeDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    select_target(&mut game, Target::Player(Q));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        act(&mut game, Action::PayCosts { payment: [0; 6] });
    }
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    assert_eq!(game.state.players[P.index()].mana, before);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.object_view(instant).zone, Zone::Exile);
}
