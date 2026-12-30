//! Real activation, hidden search, delayed death, and command-zone damage interactions.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::rng::Rng;
use rustmage_core::{cards::*, engine::*};

const DECK: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RollDice(DiceRollSpec {
                subtract_hand_size: true,
                ..DiceRollSpec::D20
            }),
            Instruction::IfDieResult {
                minimum: i64::MIN,
                maximum: 0,
                skip: 1,
            },
            Instruction::Discard {
                players: PlayerSet::Controller,
                amount: DiscardAmount::Hand,
                remember: Some(DiscardResult::Count),
            },
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 9,
                skip: 1,
            },
            Instruction::ReturnRandomGraveyardCardToHand,
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 19,
                skip: 1,
            },
            Instruction::draw(2),
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 1,
            },
            Instruction::ChooseGraveyardReturnFromEitherWithDeathTrigger { ability: 0 },
        ],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseGame(PlayerSet::EventPlayer)],
    }],
    ..CardRules::EMPTY
};

const CHEST: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 4,
            mana_component: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RollDice(DiceRollSpec::D20),
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 1,
            },
            Instruction::search_required(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::HandOrBattlefieldIfArtifact,
                tapped: false,
                reveal: false,
            }),
        ],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
const EMBLEM: Card = Card::from_catalogue_id(5338);
const DAMAGE_EMBLEM: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::OpponentLifeLostLessThan(8),
            event: &TriggerCondition::YOUR_CREATURES_COMBAT_DAMAGE_TO_OPPONENT_ONCE,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(
            PlayerSet::EventPlayer,
            AmountValue::OpponentLifeLossShortfall(8),
        )],
    }],
    ..CardRules::EMPTY
};
const COMBAT_EMBLEM: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::FirstCombatPhase,
            event: &TriggerCondition::AtStep {
                step: TriggerStep::EndCombat,
                relation: CastRelation::You,
            },
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::YOUR_CREATURE)),
        program: &[
            Instruction::Untap(Subject::Targets),
            Instruction::AdditionalCombat,
        ],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn roll(game: &mut Game, source: CardId, seed: u64) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
    game.state.rng = Rng(seed);
    pass_pair(game);
}

#[test]
fn deck_random_return_uses_the_owned_stream_and_discards_or_draws_in_the_other_bands() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Short Bow").unwrap(), &DECK)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let deck = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let cards =
            ["Opt", "Forest", "Bear Cub"].map(|name| put(&mut game, player, name, Zone::Graveyard));
        let other = put(&mut game, player.other(), "Shock", Zone::Graveyard);
        let mut draw = game.clone();
        roll(&mut draw, deck, 4); // 19
        assert_eq!(draw.hand_count(player), 2);
        assert_eq!(draw.object_view(cards[0]).zone, Zone::Graveyard);
        let mut discard = game.clone();
        let hand = (0..9)
            .map(|_| put(&mut discard, player, "Forest", Zone::Hand))
            .collect::<Vec<_>>();
        roll(&mut discard, deck, 7); // 8 - 9
        for &card in hand.iter().rev() {
            act(&mut discard, Action::Discard { card });
        }
        assert!(
            hand.iter()
                .all(|&id| discard.object_view(id).zone == Zone::Graveyard)
        );
        assert_eq!(discard.hand_count(player), 0);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: deck,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        pay(&mut game);
        assert!(game.object_view(deck).tapped);
        game.state.rng = Rng(7);
        act(&mut game, Action::Pass);
        let snapshot = game.snapshot();
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == Action::Pass)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(game.actor().unwrap(), revision, index)
            .unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&snapshot).unwrap();
        act(&mut indexed, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_view(cards[0]).zone, Zone::Hand);
        assert!(
            cards[1..]
                .iter()
                .all(|&id| game.object_view(id).zone == Zone::Graveyard)
        );
        assert_eq!(game.object_view(other).zone, Zone::Graveyard);
    }
}

#[test]
fn deck_requires_a_creature_from_either_graveyard_and_its_delayed_death_uses_the_owner() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Short Bow").unwrap(), &DECK)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let deck = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let forbidden = put(&mut game, player, "Opt", Zone::Graveyard);
        let mut empty = game.clone();
        roll(&mut empty, deck, 17);
        assert_eq!(empty.state.pending, Pending::Priority);
        assert!(empty.state.delayed_target_events.is_none());
        let ours = put(&mut game, player, "Bear Cub", Zone::Graveyard);
        let theirs = put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);
        roll(&mut game, deck, 17);
        let seen = game.observe(player.other()).effect_choice.unwrap();
        assert_eq!(
            seen.candidates,
            [game.object_ref(ours), game.object_ref(theirs)]
        );
        assert!(!seen.optional);
        let illegal = game.object_ref(forbidden);
        reject(&mut game, Action::SelectGraveyardReturn { object: illegal });
        reject(&mut game, Action::FinishGraveyardReturn);
        for target in [ours, theirs] {
            let mut chosen = game.clone();
            let expected_owner = chosen.object_view(target).owner;
            let action = Action::SelectGraveyardReturn {
                object: chosen.object_ref(target),
            };
            let before = chosen.snapshot();
            let revision = chosen.revision();
            let index = chosen
                .legal_actions()
                .iter()
                .position(|a| *a == action)
                .unwrap();
            let mut indexed = chosen.clone();
            indexed.apply_index(player, revision, index).unwrap();
            act(&mut chosen, action.clone());
            assert_eq!(chosen.snapshot(), indexed.snapshot());
            indexed.restore(&before).unwrap();
            act(&mut indexed, action);
            assert_eq!(chosen.snapshot(), indexed.snapshot());
            assert_eq!(chosen.object_view(target).controller, player);
            let delayed = chosen
                .observe(player.other())
                .delayed_target_events
                .unwrap();
            assert_eq!(delayed.len(), 1);
            assert_eq!(delayed[0].subject, chosen.object_ref(target));
            assert_eq!(delayed[0].expires_turn, None);
            chosen.move_object(deck, Zone::Exile);
            chosen.expire_turn_delayed_target_events();
            chosen.state.turn += 1;
            let mut blink = chosen.clone();
            blink.move_object(target, Zone::Exile);
            blink.move_object(target, Zone::Battlefield);
            blink.move_object(target, Zone::Graveyard);
            blink.give_priority();
            blink.prepare_triggers();
            assert!(blink.state.delayed_target_events.is_none());
            assert!(blink.state.stack.is_empty() && blink.outcome().is_none());
            chosen.change_controller(chosen.object_ref(target), player.other());
            chosen.move_object(target, Zone::Graveyard);
            chosen.give_priority();
            chosen.prepare_triggers();
            let packet = chosen.state.stack.last().unwrap();
            assert_eq!(packet.controller, player);
            assert_eq!(packet.event_player, Some(expected_owner));
            assert!(chosen.outcome().is_none());
            pass_pair(&mut chosen);
            assert_eq!(
                chosen.outcome(),
                Some(Outcome::Winner(expected_owner.other()))
            );
        }
    }
}

#[test]
fn treasure_chest_makes_an_unrestricted_required_search_and_keeps_the_hand_destination_private() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Prophetic Prism").unwrap(), &CHEST)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let chest = put(&mut game, player, "Prophetic Prism", Zone::Battlefield);
        let artifact = put(&mut game, player, "Short Bow", Zone::Library);
        let spell = put(&mut game, player, "Opt", Zone::Library);
        let foreign = put(&mut game, other, "Combat Courier", Zone::Library);
        roll(&mut game, chest, 17);
        assert_eq!(game.object_view(chest).zone, Zone::Graveyard);
        reject(&mut game, Action::FinishSearch);
        reject(&mut game, Action::ChooseSearch { card: foreign });
        let hidden = game.observe(other);
        assert!(hidden.search_choice.is_none());
        assert!(
            !hidden
                .objects
                .iter()
                .any(|r| [artifact, spell].contains(&r.id))
        );
        for (card, destination) in [
            (spell, SearchDestination::Hand),
            (artifact, SearchDestination::Hand),
            (artifact, SearchDestination::Battlefield),
        ] {
            let mut run = game.clone();
            act(&mut run, Action::ChooseSearch { card });
            act(&mut run, Action::FinishSearch);
            assert!(run.observe(other).search_destination_choice.is_none());
            let choice = run.observe(player).search_destination_choice.unwrap();
            assert_eq!(
                choice.cards.iter().map(|o| o.id).collect::<Vec<_>>(),
                [card]
            );
            assert_eq!(
                choice
                    .destinations
                    .contains(&SearchDestination::Battlefield),
                card == artifact
            );
            if card == spell {
                reject(
                    &mut run,
                    Action::ChooseSearchDestination {
                        destination: SearchDestination::Battlefield,
                    },
                );
            }
            let action = Action::ChooseSearchDestination { destination };
            let checkpoint = run.snapshot();
            let index = run
                .legal_actions()
                .iter()
                .position(|a| *a == action)
                .unwrap();
            let mut indexed = run.clone();
            indexed.apply_index(player, run.revision(), index).unwrap();
            act(&mut run, action.clone());
            assert_eq!(run.snapshot(), indexed.snapshot());
            indexed.restore(&checkpoint).unwrap();
            act(&mut indexed, action);
            assert_eq!(indexed.snapshot(), run.snapshot());
            let seen = run.observe(other);
            assert_eq!(
                run.object_view(card).zone,
                if destination == SearchDestination::Hand {
                    Zone::Hand
                } else {
                    Zone::Battlefield
                }
            );
            assert_eq!(
                seen.objects.iter().any(|row| row.id == card),
                destination == SearchDestination::Battlefield
            );
            assert!(seen.last_library_reveal.is_none());
            assert_eq!(run.state.players[player.index()].library.len(), 9);
        }
    }
}

fn attack(game: &mut Game, ids: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in ids {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    pass_pair(game);
    act(game, Action::FinishBlockers);
    pass_pair(game);
}

#[test]
fn combat_damage_emblem_groups_sources_and_rechecks_gross_life_loss_on_resolution() {
    let _rules = fixture_rules::activate(&[(EMBLEM, &DAMAGE_EMBLEM)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        game.create_emblem(player, EMBLEM);
        let attackers = [
            put(&mut game, player, "Bear Cub", Zone::Battlefield),
            put(&mut game, player, "Grizzly Bears", Zone::Battlefield),
        ];
        attack(&mut game, &attackers);
        assert_eq!(game.state.stack.len(), 1);
        let trigger = game.state.stack.last().unwrap();
        assert_eq!(trigger.event_player, Some(opponent));
        assert_eq!(game.state.players[opponent.index()].life, 16);
        let mut gained = game.clone();
        gained.gain_life(opponent, 3);
        pass_pair(&mut gained);
        assert_eq!(gained.state.players[opponent.index()].life, 15);
        let mut enough = game.clone();
        enough.lose_life(opponent, 5);
        pass_pair(&mut enough);
        assert_eq!(enough.state.players[opponent.index()].life, 11);
        pass_pair(&mut game);
        assert_eq!(game.state.players[opponent.index()].life, 12);
    }
}

#[test]
fn end_of_first_combat_emblem_untaps_its_exact_target_and_schedules_only_one_extra_combat() {
    let _rules = fixture_rules::activate(&[(EMBLEM, &COMBAT_EMBLEM)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        game.create_emblem(player, EMBLEM);
        let target = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        game.begin_step(Step::BeginCombat);
        game.state.objects[target as usize].tapped = true;
        game.begin_step(Step::EndCombat);
        game.give_priority();
        game.prepare_triggers();
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(enemy),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        let mut stale = game.clone();
        stale.move_object(target, Zone::Graveyard);
        stale.move_object(target, Zone::Battlefield);
        pass_pair(&mut stale);
        assert_eq!(stale.observe(player).additional_combats, 0);
        pass_pair(&mut game);
        assert!(!game.object_view(target).tapped);
        assert_eq!(game.observe(player).additional_combats, 1);
        pass_pair(&mut game);
        assert_eq!(game.state.step, Step::BeginCombat);
        game.begin_step(Step::EndCombat);
        game.give_priority();
        game.prepare_triggers();
        assert_eq!(game.state.pending, Pending::Priority);
        assert!(game.state.stack.is_empty());
    }
}

#[test]
fn command_zone_keyword_grants_apply_with_and_without_an_active_removal_effect() {
    let granted = Keywords::VIGILANCE
        .union(Keywords::TRAMPLE)
        .union(Keywords::INDESTRUCTIBLE);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let own = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let other = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
        let saved = game.snapshot();
        game.create_emblem(p, Card::from_catalogue_id(5338)); // Vivien Reid
        assert!(game.object_view(own).keywords.contains(granted));
        assert!(!game.object_view(other).keywords.contains(granted));
        assert_eq!(stats(&game, own), (4, 4));
        let aura = put(&mut game, p, "Witness Protection", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(other)));
        settle(&mut game);
        assert!(game.object_view(own).keywords.contains(granted));
        assert!(!game.object_view(other).keywords.contains(granted));
        game.move_object(aura, Zone::Graveyard);
        assert!(game.object_view(own).keywords.contains(granted));
        game.change_controller(game.object_ref(own), p.other());
        assert!(!game.object_view(own).keywords.contains(granted));
        game.restore(&saved).unwrap();
        assert!(!game.object_view(own).keywords.contains(granted));
    }
}
