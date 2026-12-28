//! Played Aether Revolt white and blue card definitions.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

fn optional(game: &mut Game, accept: bool) {
    act(game, Action::ChooseOptional { accept });
}

fn stats(game: &Game, card: CardId) -> (i128, i128) {
    let view = game.object_view(card);
    (view.power, view.toughness)
}

fn energy(game: &Game, player: Player) -> u64 {
    game.state.players[player.index()].player_counter(PlayerCounterKind::Energy)
}

fn activate(game: &mut Game, card: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn advance(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..24 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::FinishBlockers)
        });
    }
    panic!("expected combat or resolution decision");
}

fn attack(game: &mut Game, card: CardId) {
    advance(game, |g| g.state.pending == Pending::Attackers);
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

fn new_tokens(game: &Game, player: Player) -> Vec<ObjectView> {
    game.controlled_token_ids(player)
        .map(|id| game.object_view(id))
        .collect()
}

#[test]
fn aerial_modification_and_admiral_change_live_vehicle_characteristics() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Cultivator's Caravan", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Cultivator's Caravan", Zone::Battlefield);
    let ground = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let admiral = put(&mut game, P, "Aeronaut Admiral", Zone::Hand);
    let aura = put(&mut game, P, "Aerial Modification", Zone::Hand);
    let removal = put(&mut game, Q, "Disenchant", Zone::Hand);
    cast(&mut game, admiral, None);
    settle(&mut game);
    assert!(game.keywords(admiral).contains(Keywords::FLYING));
    assert!(game.keywords(own).contains(Keywords::FLYING));
    assert!(!game.keywords(opposing).contains(Keywords::FLYING));
    assert!(!game.keywords(ground).contains(Keywords::FLYING));
    assert_eq!(game.current_kinds(own) & 17, 16);

    cast(&mut game, aura, Some(Target::Card(opposing)));
    settle(&mut game);
    assert_eq!(game.current_kinds(opposing) & 17, 17);
    assert_eq!(stats(&game, opposing), (7, 7));
    assert!(game.keywords(opposing).contains(Keywords::FLYING));
    act(&mut game, Action::Pass);
    cast(&mut game, removal, Some(Target::Card(aura)));
    settle(&mut game);
    assert_eq!(game.current_kinds(opposing) & 17, 16);
    assert!(!game.keywords(opposing).contains(Keywords::FLYING));
}

#[test]
fn inspector_and_swooper_pay_energy_for_a_servo_during_attack() {
    for (name, vigilance) in [("Aether Inspector", true), ("Aether Swooper", false)] {
        let mut game = scenario(P);
        let source = put(&mut game, P, name, Zone::Hand);
        cast(&mut game, source, None);
        settle(&mut game);
        assert_eq!(energy(&game, P), 2);
        assert!(game.keywords(source).contains(if vigilance {
            Keywords::VIGILANCE
        } else {
            Keywords::FLYING
        }));
        game.state.objects[source as usize].summoning_sick = false;
        attack(&mut game, source);
        advance(&mut game, |g| {
            g.legal_actions()
                .contains(&Action::ChooseOptional { accept: true })
        });
        assert_eq!(game.object_view(source).tapped, !vigilance);

        let mut declined = game.clone();
        optional(&mut declined, false);
        settle(&mut declined);
        assert_eq!(energy(&declined, P), 2);
        assert!(new_tokens(&declined, P).is_empty());

        optional(&mut game, true);
        settle(&mut game);
        assert_eq!(energy(&game, P), 0);
        let tokens = new_tokens(&game, P);
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].name(), "Servo");
        assert_eq!(tokens[0].kinds & 17, 17);
        assert_eq!(
            (tokens[0].power, tokens[0].toughness, tokens[0].colors),
            (1, 1, 0)
        );
    }
}

#[test]
fn miner_whale_and_moray_commit_their_exact_energy_costs() {
    let mut game = scenario(P);
    let miner = put(&mut game, Q, "Aethergeode Miner", Zone::Battlefield);
    game.change_controller(game.object_ref(miner), P);
    game.state.objects[miner as usize].summoning_sick = false;
    attack(&mut game, miner);
    settle(&mut game);
    assert_eq!(energy(&game, P), 2);
    let old = game.object_ref(miner);
    activate(&mut game, miner);
    assert_eq!(energy(&game, P), 0);
    settle(&mut game);
    assert_ne!(game.object_ref(miner), old);
    assert_eq!(game.object_view(miner).controller, Q);

    let mut game = scenario(P);
    let whale = put(&mut game, P, "Aethertide Whale", Zone::Hand);
    let moray = put(&mut game, P, "Shipwreck Moray", Zone::Hand);
    cast(&mut game, whale, None);
    settle(&mut game);
    assert_eq!(energy(&game, P), 6);
    assert!(game.keywords(whale).contains(Keywords::FLYING));
    activate(&mut game, whale);
    assert_eq!(energy(&game, P), 2);
    settle(&mut game);
    assert_eq!(game.object_view(whale).zone, Zone::Hand);
    cast(&mut game, moray, None);
    settle(&mut game);
    assert_eq!(energy(&game, P), 6);
    for expected in [(2, 3), (4, 1)] {
        activate(&mut game, moray);
        settle(&mut game);
        assert_eq!(stats(&game, moray), expected);
    }
    activate(&mut game, moray);
    settle(&mut game);
    assert_eq!(energy(&game, P), 3);
    assert_eq!(game.object_view(moray).zone, Zone::Graveyard);
}

#[test]
fn revolt_controls_entry_triggers_and_end_step_growth() {
    for revolt in [false, true] {
        let mut game = scenario(P);
        let friend = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        let backup = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        game.state.objects[enemy as usize].tapped = true;
        let untapped = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let adventure = put(&mut game, P, "Airdrop Aeronauts", Zone::Hand);
        let harpooner = put(&mut game, P, "Deadeye Harpooner", Zone::Hand);
        let recruit = put(&mut game, P, "Solemn Recruit", Zone::Hand);
        let unity = put(&mut game, P, "Call for Unity", Zone::Hand);
        let bounce = put(&mut game, P, "Unsummon", Zone::Hand);
        if revolt {
            cast(&mut game, bounce, Some(Target::Card(friend)));
            settle(&mut game);
        }
        cast(&mut game, adventure, None);
        settle(&mut game);
        assert!(game.keywords(adventure).contains(Keywords::FLYING));
        assert_eq!(
            game.state.players[P.index()].life,
            if revolt { 25 } else { 20 }
        );
        cast(&mut game, harpooner, None);
        pass_pair(&mut game);
        if revolt {
            for card in [backup, untapped] {
                reject(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Card(card),
                    },
                );
            }
            target(&mut game, enemy);
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(enemy).zone,
            if revolt {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        cast(&mut game, recruit, None);
        settle(&mut game);
        assert!(game.keywords(recruit).contains(Keywords::DOUBLE_STRIKE));
        cast(&mut game, unity, None);
        settle(&mut game);
        game.begin_step(Step::End);
        game.prepare_triggers();
        if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        settle(&mut game);
        let counters = u64::from(revolt);
        assert_eq!(game.counter_count(unity, CounterKind::Unity), counters);
        assert_eq!(game.counter_count(recruit, CounterKind::PlusOne), counters);
        assert_eq!(stats(&game, backup), if revolt { (3, 3) } else { (2, 2) });
        assert_eq!(stats(&game, recruit), if revolt { (4, 4) } else { (2, 2) });
    }
}

#[test]
fn barals_expertise_bounces_a_group_and_then_checks_whole_hand_cards() {
    let mut game = scenario(P);
    let expertise = put(&mut game, P, "Baral's Expertise", Zone::Hand);
    let own = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let split = put(&mut game, P, "Consign // Oblivion", Zone::Hand);
    announce(
        &mut game,
        expertise,
        &[Target::Card(own), Target::Card(opposing)],
    );
    pass_pair(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.object_view(opposing).zone, Zone::Hand);
    assert!(game.observe(Q).resolution_free_casts.is_none());
    let split = game.object_ref(split);
    reject(
        &mut game,
        Action::CastFreeDuringResolution {
            object: split,
            face: CastFace::SplitLeft,
        },
    );
    let recast = game.object_ref(own);
    act(
        &mut game,
        Action::CastFreeDuringResolution {
            object: recast,
            face: CastFace::Normal,
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Battlefield);
}

#[test]
fn baral_reduces_a_spell_and_loots_after_an_actual_counter() {
    let mut game = scenario(P);
    let baral = put(&mut game, P, "Baral, Chief of Compliance", Zone::Hand);
    cast(&mut game, baral, None);
    settle(&mut game);
    let victim = put(&mut game, Q, "Shock", Zone::Hand);
    let counter = put(&mut game, P, "Negate", Zone::Hand);
    let discard = put(&mut game, P, "Island", Zone::Hand);
    game.state.players[P.index()].mana = [0, 1, 0, 0, 0, 0];
    act(&mut game, Action::Pass);
    cast(&mut game, victim, Some(Target::Player(P)));
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(victim)));
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    pass_pair(&mut game);
    pass_pair(&mut game);
    optional(&mut game, true);
    choose(
        &mut game,
        |action| matches!(action, Action::Discard { card } if *card == discard),
    );
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[P.index()].life, 20);
}

#[test]
fn crackdown_and_arrest_exile_only_opposing_artifacts_or_creatures() {
    for name in ["Consulate Crackdown", "Thopter Arrest"] {
        let mut game = scenario(P);
        let ward = put(&mut game, P, name, Zone::Hand);
        let first = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
        let second = put(&mut game, Q, "Ornithopter", Zone::Battlefield);
        let friend = put(&mut game, P, "Mind Stone", Zone::Battlefield);
        let creature = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        let removal = put(&mut game, Q, "Disenchant", Zone::Hand);
        cast(&mut game, ward, None);
        if name == "Thopter Arrest" {
            pass_pair(&mut game);
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(friend),
                },
            );
            assert!(game.legal_actions().contains(&Action::ChooseTarget {
                target: Target::Card(creature)
            }));
            target(&mut game, first);
        }
        settle(&mut game);
        assert_eq!(game.object_view(first).zone, Zone::Exile);
        assert_eq!(
            game.object_view(second).zone,
            if name == "Thopter Arrest" {
                Zone::Battlefield
            } else {
                Zone::Exile
            }
        );
        assert_eq!(game.object_view(friend).zone, Zone::Battlefield);
        assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
        let old = game.object_ref(first);
        act(&mut game, Action::Pass);
        cast(&mut game, removal, Some(Target::Card(ward)));
        settle(&mut game);
        assert_eq!(game.object_view(first).zone, Zone::Battlefield);
        assert_eq!(game.object_view(first).controller, Q);
        assert_ne!(game.object_ref(first), old);
        assert_eq!(game.object_view(second).zone, Zone::Battlefield);
    }
}

#[test]
fn dismissal_divides_damage_among_combat_targets() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let waiting = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, P, "Deft Dismissal", Zone::Hand);
    attack(&mut game, attacker);
    pass_pair(&mut game);
    act(&mut game, Action::Block { blocker, attacker });
    act(&mut game, Action::FinishBlockers);
    game.state.players[P.index()].mana = [1, 0, 0, 0, 0, 3];
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(waiting),
        },
    );
    target(&mut game, attacker);
    target(&mut game, blocker);
    act(&mut game, Action::FinishTargets);
    reject(&mut game, Action::AllocateTargetAmount { amount: 0 });
    act(&mut game, Action::AllocateTargetAmount { amount: 1 });
    act(&mut game, Action::AllocateTargetAmount { amount: 2 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(attacker).damage, 1);
    assert_eq!(game.object_view(blocker).damage, 2);
}

#[test]
fn disallow_counters_an_ability_and_leaves_its_source_in_play() {
    let mut game = scenario(P);
    let source = put(&mut game, Q, "Prodigal Pyromancer", Zone::Battlefield);
    let disallow = put(&mut game, P, "Disallow", Zone::Hand);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let ability = game.state.stack.last().unwrap().id;
    act(&mut game, Action::Pass);
    cast(&mut game, disallow, Some(Target::Stack(ability)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert!(game.object_view(source).tapped);
}

#[test]
fn archangel_replaces_lethal_loss_and_exiles_itself() {
    let mut game = scenario(P);
    let angel = put(&mut game, P, "Exquisite Archangel", Zone::Hand);
    let shock = put(&mut game, Q, "Shock", Zone::Hand);
    cast(&mut game, angel, None);
    settle(&mut game);
    assert!(game.keywords(angel).contains(Keywords::FLYING));
    game.state.players[P.index()].life = 2;
    act(&mut game, Action::Pass);
    cast(&mut game, shock, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.outcome(), None);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.object_view(angel).zone, Zone::Exile);
}

#[test]
fn guardian_and_stratagem_blink_exact_permanents_under_their_owners() {
    let mut game = scenario(P);
    let guardian = put(&mut game, P, "Felidar Guardian", Zone::Hand);
    let land = put(&mut game, Q, "Island", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Forest", Zone::Battlefield);
    game.change_controller(game.object_ref(land), P);
    let held = game.object_ref(land);
    cast(&mut game, guardian, None);
    pass_pair(&mut game);
    for card in [guardian, opposing] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    target(&mut game, land);
    pass_pair(&mut game);
    let mut decline = game.clone();
    optional(&mut decline, false);
    settle(&mut decline);
    assert_eq!(decline.object_ref(land), held);
    optional(&mut game, true);
    settle(&mut game);
    assert_ne!(game.object_ref(land), held);
    assert_eq!(game.object_view(land).controller, Q);

    let spell = put(&mut game, P, "Illusionist's Stratagem", Zone::Hand);
    let borrowed = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.change_controller(game.object_ref(borrowed), P);
    let second = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let old = [game.object_ref(second), game.object_ref(borrowed)];
    let mut nobody = game.clone();
    announce(&mut nobody, spell, &[]);
    settle(&mut nobody);
    assert_eq!(nobody.object_ref(borrowed), old[1]);
    assert_eq!(nobody.state.players[P.index()].cards_drawn_this_turn, 1);
    announce(
        &mut game,
        spell,
        &[Target::Card(second), Target::Card(borrowed)],
    );
    settle(&mut game);
    assert_ne!(game.object_ref(second), old[0]);
    assert_ne!(game.object_ref(borrowed), old[1]);
    assert_eq!(game.object_view(borrowed).controller, Q);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn drake_blocks_a_flying_creature_but_not_a_flying_artifact() {
    let mut game = scenario(P);
    let artifact = put(&mut game, P, "Ornithopter", Zone::Battlefield);
    let flying = put(&mut game, P, "Ghirapur Osprey", Zone::Battlefield);
    let drake = put(&mut game, Q, "Hinterland Drake", Zone::Battlefield);
    assert!(game.keywords(drake).contains(Keywords::FLYING));
    advance(&mut game, |g| g.state.pending == Pending::Attackers);
    for card in [artifact, flying] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: drake,
            attacker: artifact,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: drake,
            attacker: flying,
        },
    );
    act(&mut game, Action::FinishBlockers);
    assert!(game.state.blocks.contains(&(drake, flying)));
}

#[test]
fn mechanized_production_wins_after_creating_the_eighth_artifact() {
    let mut game = scenario(P);
    let subject = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    for _ in 0..6 {
        put(&mut game, P, "Mind Stone", Zone::Battlefield);
    }
    let other = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    let aura = put(&mut game, P, "Mechanized Production", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: aura });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    target(&mut game, subject);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.outcome(), None);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(new_tokens(&game, P)[0].name(), "Mind Stone");
    assert_eq!(game.outcome(), Some(Outcome::Winner(P)));
}
