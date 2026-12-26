//! Graveyard exile triggers look back to the same world as battlefield departures.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const GLOBAL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            event: &TriggerCondition::CardsExiledFromBattlefieldOrGraveyard,
            guard: StepGuard::YourTurn,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 7)],
    }],
    ..CardRules::EMPTY
};
const CONTROLLED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreaturesOrGraveyardCardsExiled,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 7)],
    }],
    ..CardRules::EMPTY
};
fn commit(g: &mut Game, moves: Vec<entries::EntryMove>) {
    g.stage_entries(moves, None);
    g.advance_entries();
}
fn finish(g: &mut Game) {
    if !g.state.pending_triggers.is_empty() {
        act(g, Action::Pass);
    }
    settle(g);
}

#[test]
fn simultaneous_departing_observer_sees_a_graveyard_exile_for_both_seats() {
    for rules in [&GLOBAL, &CONTROLLED] {
        let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, rules)]);
        for player in [Player::P0, Player::P1] {
            let mut g = scenario(player);
            let observer = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
            let victim = put(&mut g, player, "Savannah Lions", Zone::Graveyard);
            let moves = vec![
                g.entry_move(observer, Zone::Hand, false),
                g.entry_move(victim, Zone::Exile, false),
            ];
            commit(&mut g, moves);
            assert_eq!(g.state.pending_triggers.len(), 1);
            if matches!(
                rules.triggers[0].condition,
                TriggerCondition::ControlledCreaturesOrGraveyardCardsExiled
            ) {
                assert_eq!(
                    g.state.pending_triggers[0].exiled_trigger_cards.as_deref(),
                    Some(&vec![g.object_ref(victim)])
                );
            }
            finish(&mut g);
            assert_eq!(g.state.players[player.index()].life, 27);
            assert_eq!(g.state.objects[observer as usize].zone, Zone::Hand);
        }
    }
}

#[test]
fn simultaneous_new_observer_does_not_see_the_graveyard_exile() {
    for rules in [&GLOBAL, &CONTROLLED] {
        let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, rules)]);
        let mut g = scenario(Player::P0);
        let observer = put(&mut g, Player::P0, "Grizzly Bears", Zone::Graveyard);
        let victim = put(&mut g, Player::P0, "Savannah Lions", Zone::Graveyard);
        let moves = vec![
            g.entry_move(observer, Zone::Battlefield, false),
            g.entry_move(victim, Zone::Exile, false),
        ];
        commit(&mut g, moves);
        assert!(g.state.pending_triggers.is_empty());
        assert_eq!(g.state.objects[observer as usize].zone, Zone::Battlefield);
        assert_eq!(g.state.players[0].life, 20);
    }
}

#[test]
fn removal_of_ability_suppression_in_the_same_event_does_not_create_a_trigger() {
    for rules in [&GLOBAL, &CONTROLLED] {
        let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, rules)]);
        let mut g = scenario(Player::P0);
        let observer = put(&mut g, Player::P0, "Grizzly Bears", Zone::Battlefield);
        let aura = put(&mut g, Player::P1, "Witness Protection", Zone::Battlefield);
        g.state.objects[aura as usize].attached_to = Some(g.object_ref(observer));
        assert!(!g.object_view(observer).printed_abilities_available());
        let victim = put(&mut g, Player::P0, "Savannah Lions", Zone::Graveyard);
        let moves = vec![
            g.entry_move(aura, Zone::Hand, false),
            g.entry_move(victim, Zone::Exile, false),
        ];
        commit(&mut g, moves);
        assert!(g.object_view(observer).printed_abilities_available());
        assert!(g.state.pending_triggers.is_empty());
        assert_eq!(g.state.players[0].life, 20);
    }
}

#[test]
fn a_new_ability_suppression_does_not_erase_the_pre_event_trigger() {
    for rules in [&GLOBAL, &CONTROLLED] {
        let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, rules)]);
        let mut g = scenario(Player::P0);
        let observer = put(&mut g, Player::P0, "Grizzly Bears", Zone::Battlefield);
        let aura = put(&mut g, Player::P1, "Witness Protection", Zone::Exile);
        let victim = put(&mut g, Player::P0, "Savannah Lions", Zone::Graveyard);
        let mut aura_move = g.entry_move(aura, Zone::Battlefield, false);
        aura_move.attachment = Some(g.object_ref(observer));
        let moves = vec![aura_move, g.entry_move(victim, Zone::Exile, false)];
        commit(&mut g, moves);
        assert!(!g.object_view(observer).printed_abilities_available());
        assert_eq!(g.state.pending_triggers.len(), 1);
        finish(&mut g);
        assert_eq!(g.state.players[0].life, 27);
    }
}

#[test]
fn departing_stolen_observer_keeps_its_pre_event_controller() {
    for rules in [&GLOBAL, &CONTROLLED] {
        let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, rules)]);
        let mut g = scenario(Player::P1);
        let observer = put(&mut g, Player::P0, "Grizzly Bears", Zone::Battlefield);
        g.state.objects[observer as usize].controller = Player::P1;
        let victim = put(&mut g, Player::P1, "Savannah Lions", Zone::Graveyard);
        let moves = vec![
            g.entry_move(observer, Zone::Hand, false),
            g.entry_move(victim, Zone::Exile, false),
        ];
        commit(&mut g, moves);
        assert_eq!(g.state.pending_triggers.len(), 1);
        assert_eq!(g.state.pending_triggers[0].controller, Player::P1);
        finish(&mut g);
        assert_eq!(g.state.players[1].life, 27);
        assert_eq!(g.state.players[0].life, 20);
    }
}

#[test]
fn global_noncreature_exiles_and_controlled_creature_filters_stay_distinct() {
    for (rules, expected) in [(&GLOBAL, 27), (&CONTROLLED, 20)] {
        let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, rules)]);
        let mut g = scenario(Player::P0);
        put(&mut g, Player::P0, "Grizzly Bears", Zone::Battlefield);
        let victim = put(&mut g, Player::P0, "Forest", Zone::Graveyard);
        g.move_object(victim, Zone::Exile);
        finish(&mut g);
        assert_eq!(g.state.players[0].life, expected);
    }
}

#[test]
fn pending_foreign_attachment_preserves_lookback_across_raw_index_and_restore() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &GLOBAL)]);
    let mut g = scenario(Player::P0);
    let observer = put(&mut g, Player::P0, "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut g, Player::P1, "Witness Protection", Zone::Exile);
    let victim = put(&mut g, Player::P0, "Savannah Lions", Zone::Graveyard);
    let moves = vec![
        g.entry_move(aura, Zone::Battlefield, false),
        g.entry_move(victim, Zone::Exile, false),
    ];
    commit(&mut g, moves);
    assert!(matches!(
        g.state.pending,
        Pending::AuraEntry { player: Player::P1 }
    ));
    let action = Action::ChooseAuraAttachment {
        object: g.object_ref(observer),
    };
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let saved = g.snapshot();
    let revision = g.revision();
    let mut owned = {
        let parent = g.clone();
        parent.clone()
    };
    act(&mut g, action.clone());
    owned.apply_index(Player::P1, revision, index).unwrap();
    assert_eq!(g.snapshot(), owned.snapshot());
    g.restore(&saved).unwrap();
    assert_eq!(
        g.apply_index(Player::P1, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut g, action);
    assert_eq!(g.snapshot(), owned.snapshot());
    // Applying the Aura choice may already publish the captured trigger.
    assert_eq!(g.state.pending_triggers.len() + g.state.stack.len(), 1);
    finish(&mut g);
    finish(&mut owned);
    assert_eq!(g.snapshot(), owned.snapshot());
    assert_eq!(g.state.players[0].life, 27);
}

const SOURCE_EXILE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::ControllerLifeAboveStarting { minimum: 15 },
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::ExileSourceAndBattlefieldGroup(&[BattlefieldFilter {
                kinds: 1 | 16,
                relation: 1,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }]),
        ],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn exact_source_and_filtered_permanents_exile_in_one_departure_batch() {
    fn settle_exile(game: &mut Game) {
        for _ in 0..12 {
            match game.state.pending {
                Pending::OrderTriggers { .. } => {
                    choose(game, |action| matches!(action, Action::PutTrigger { .. }));
                }
                Pending::Priority if game.state.stack.is_empty() => return,
                Pending::Priority => act(game, Action::Pass),
                _ => panic!("unexpected exile batch choice {:?}", game.state.pending),
            }
        }
        panic!("exile batch did not settle");
    }

    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &GLOBAL),
        (Card::HillGiant, &SOURCE_EXILE),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let observer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let artifact_creature = put(&mut game, opponent, "Gingerbrute", Zone::Battlefield);
        let artifact_land = put(&mut game, opponent, "Treasure Vault", Zone::Battlefield);
        let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
        let friendly = put(&mut game, player, "Short Bow", Zone::Battlefield);
        game.state.players[player.index()].life = 35;
        choose(
            &mut game,
            |action| matches!(action, Action::Activate { card, ability: 0, .. } if *card == source),
        );
        act(&mut game, Action::Pass);
        let mut below = game.clone();
        below.state.players[player.index()].life = 34;
        settle_exile(&mut below);
        assert_eq!(below.object_view(source).zone, Zone::Battlefield);
        assert_eq!(below.object_view(creature).zone, Zone::Battlefield);

        let mut replaced = game.clone();
        replaced.move_object(source, Zone::Hand);
        replaced.move_object(source, Zone::Battlefield);
        assert_ne!(game.object_ref(source), replaced.object_ref(source));
        settle_exile(&mut replaced);
        assert_eq!(replaced.object_view(source).zone, Zone::Battlefield);
        assert_eq!(replaced.object_view(creature).zone, Zone::Exile);
        assert_eq!(replaced.state.players[player.index()].life, 42);

        let mut stolen = game.clone();
        stolen.record_control(stolen.object_ref(source), opponent, None);
        settle_exile(&mut stolen);
        assert_eq!(stolen.object_view(source).zone, Zone::Exile);
        assert_eq!(stolen.state.players[player.index()].life, 42);

        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == Action::Pass)
            .unwrap();
        let root = game.snapshot();
        let mut indexed = game.clone();
        indexed.apply_index(opponent, revision, index).unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        game.restore(&root).unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle_exile(&mut game);
        for id in [source, creature, artifact_creature, artifact_land] {
            assert_eq!(game.object_view(id).zone, Zone::Exile);
        }
        for id in [observer, land, friendly] {
            assert_eq!(game.object_view(id).zone, Zone::Battlefield);
        }
        assert_eq!(game.state.players[player.index()].life, 42);
    }
}
