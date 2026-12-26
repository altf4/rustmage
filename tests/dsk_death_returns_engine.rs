//! Exact death receipts for immediate returns and delayed sacrifices.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const CREATURE: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Creature));
const WATCHER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ReturnDeath(ReturnDeathFilter::Creature(
            CastRelation::Opponent,
        )),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayEventPlayerLife { amount: 3, skip: 1 },
            Instruction::Skip(1),
            Instruction::ReturnDeathCardWithCounters {
                under_controller: true,
                tapped: false,
                counter: CounterKind::Finality,
                amount: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const DESTROY_RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        CREATURE,
        &[
            Instruction::DestroyTargetsRememberCreatureCards,
            Instruction::ReturnRememberedCardsForOwnEndStep,
        ],
    ),
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn consecutive_graveyard_returns_exclude_the_first_choice_even_when_its_move_fails() {
    const RETURNS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::ChooseGraveyardCreatureReturnRememberChoice,
                Instruction::ReturnAnotherGraveyardCreatureToHand,
            ],
        ),
        ..CardRules::EMPTY
    };
    struct Prevent;
    impl Drop for Prevent {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(None));
        }
    }

    let _scope = fixture_rules::activate(&[(card("Opt"), &RETURNS)]);
    let player = Player::P0;
    for (first, other, prevent) in [
        (false, false, false),
        (true, false, false),
        (true, true, false),
        (true, false, true),
        (true, true, true),
    ] {
        let mut game = scenario(player);
        let first = first.then(|| put(&mut game, player, "Bear Cub", Zone::Graveyard));
        let other = other.then(|| put(&mut game, player, "Bear Cub", Zone::Graveyard));
        let opposing = put(&mut game, player.other(), "Bear Cub", Zone::Graveyard);
        let land = put(&mut game, player, "Island", Zone::Graveyard);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        cast(&mut game, spell, None);
        pass_pair(&mut game);

        let Some(first) = first else {
            assert_eq!(game.state.pending, Pending::Priority);
            assert!(game.state.stack.is_empty());
            continue;
        };
        assert_eq!(game.state.pending, Pending::EffectChoice { player });
        reject(&mut game, Action::FinishGraveyardReturn);
        let object = game.object_ref(first);
        let _prevent = Prevent;
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(prevent.then_some(object)));
        act(&mut game, Action::SelectGraveyardReturn { object });
        if prevent {
            assert_eq!(game.object_ref(first), object);
            assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        } else {
            assert_eq!(game.object_view(first).zone, Zone::Battlefield);
        }
        if let Some(other) = other {
            assert_eq!(game.state.pending, Pending::EffectChoice { player });
            for id in [first, opposing, land] {
                let object = game.object_ref(id);
                let wrong = Action::SelectGraveyardReturn { object };
                assert!(!game.legal_actions().contains(&wrong));
                reject(&mut game, wrong);
            }
            for decline in [
                Action::FinishGraveyardReturn,
                Action::DeclineEffectPayment,
                Action::ChooseOptional { accept: false },
            ] {
                reject(&mut game, decline);
            }
            let exact = game.object_ref(other);
            act(&mut game, Action::SelectGraveyardReturn { object: exact });
            assert_eq!(game.object_view(other).zone, Zone::Hand);
        }
        assert_eq!(game.state.pending, Pending::Priority);
        assert!(game.state.stack.is_empty());
    }
}

#[test]
fn a_counterless_death_returns_the_exact_card_tapped_to_its_owner() {
    const RETURNER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::ReturnDeath(ReturnDeathFilter::SourceWithoutCounters),
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDeathCardWithCounters {
                under_controller: false,
                tapped: true,
                counter: CounterKind::Stun,
                amount: 2,
            }],
        }],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &RETURNER)]);
    let caster = Player::P0;
    let owner = caster.other();
    let mut game = scenario(caster);
    let creature = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
    game.change_controller(game.object_ref(creature), caster);
    let original = game.object_ref(creature);
    let removal = put(&mut game, caster, "Murder", Zone::Hand);
    let mut counted = game.clone();
    counted.add_counter(creature, CounterKind::Nest, 1);
    for branch in [&mut game, &mut counted] {
        cast(branch, removal, Some(Target::Card(creature)));
        pass_pair(branch);
        assert_eq!(branch.object_view(creature).zone, Zone::Graveyard);
    }
    assert!(counted.state.stack.is_empty());
    let death = game.object_ref(creature);
    assert_ne!(death, original);
    let mut stale = game.clone();
    stale.move_object(creature, Zone::Exile);
    stale.move_object(creature, Zone::Graveyard);
    assert_ne!(stale.object_ref(creature), death);
    settle(&mut stale);
    assert_eq!(stale.object_view(creature).zone, Zone::Graveyard);

    let saved = game.snapshot();
    let mut indexed = game.clone();
    let actor = indexed.actor().unwrap();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == Action::Pass)
        .unwrap();
    indexed
        .apply_index(actor, indexed.revision(), index)
        .unwrap();
    act(&mut game, Action::Pass);
    settle(&mut indexed);
    settle(&mut game);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.object_ref(creature), death);
    assert_eq!(game.object_view(creature).controller, owner);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert!(game.object_view(creature).tapped);
    assert_eq!(game.counter_count(creature, CounterKind::Stun), 2);
}

#[test]
fn destroy_and_return_uses_only_actual_creature_cards_and_sacrifices_exact_entrants() {
    let _scope = fixture_rules::activate(&[(card("Murder"), &DESTROY_RETURN)]);
    let caster = Player::P1;
    let owner = caster.other();
    let mut game = scenario(caster);
    let creature = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
    let token = game.state.objects.len() as CardId;
    game.create_tokens(owner, Card::from_catalogue_id(5258), 1, false);
    let removal = put(&mut game, caster, "Murder", Zone::Hand);
    let original = game.object_ref(creature);
    let mut finality = game.clone();
    finality.add_counter(creature, CounterKind::Finality, 1);
    let mut indestructible = game.clone();
    indestructible.state.objects[creature as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    let mut token_only = game.clone();
    for (branch, victim, destination) in [
        (&mut finality, creature, Zone::Exile),
        (&mut indestructible, creature, Zone::Battlefield),
        (&mut token_only, token, Zone::Outside),
    ] {
        cast(branch, removal, Some(Target::Card(victim)));
        settle(branch);
        assert_eq!(branch.state.objects[victim as usize].zone, destination);
        assert!(branch.observe(caster).delayed_sacrifices.is_empty());
    }

    cast(&mut game, removal, Some(Target::Card(creature)));
    settle(&mut game);
    let returned = game.object_ref(creature);
    assert_ne!(returned, original);
    assert_eq!(game.object_view(creature).controller, caster);
    assert_eq!(game.object_view(creature).owner, owner);
    let delays = game.observe(caster).delayed_sacrifices;
    assert_eq!(delays.len(), 1);
    assert!(delays[0].own_end_step);
    assert_eq!(delays[0].tokens, [returned]);

    let mut blink = game.clone();
    blink.move_object(creature, Zone::Exile);
    blink.move_object(creature, Zone::Battlefield);
    assert_ne!(blink.object_ref(creature), returned);
    for (branch, destination) in [
        (&mut game, Zone::Graveyard),
        (&mut blink, Zone::Battlefield),
    ] {
        branch.begin_step(Step::End);
        branch.prepare_triggers();
        settle(branch);
        assert_eq!(branch.object_view(creature).zone, destination);
    }
}

#[test]
fn destroy_and_return_waits_for_a_linked_entry_choice_without_giving_priority() {
    let _scope = fixture_rules::activate(&[(card("Murder"), &DESTROY_RETURN)]);
    let caster = Player::P0;
    let owner = caster.other();
    let mut game = scenario(caster);
    let automaton = put(&mut game, owner, "Adaptive Automaton", Zone::Battlefield);
    let bodyguard = put(&mut game, owner, "Werefox Bodyguard", Zone::Hand);
    let removal = put(&mut game, caster, "Murder", Zone::Hand);

    act(&mut game, Action::Pass);
    cast(&mut game, bodyguard, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(automaton),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.object_view(automaton).zone, Zone::Exile);

    cast(&mut game, removal, Some(Target::Card(bodyguard)));
    pass_pair(&mut game);
    let graveyard = game.object_ref(bodyguard);
    assert_eq!(game.object_view(bodyguard).zone, Zone::Graveyard);
    assert_eq!(game.object_view(automaton).zone, Zone::Exile);
    assert_eq!(game.object_view(removal).zone, Zone::Stack);
    assert_eq!(game.state.pending, Pending::EntryValue { player: owner });
    reject(&mut game, Action::Pass);

    let value = EntryChoiceValue::CreatureType(CreatureType::from_name("Bear").unwrap());
    let choice = Action::ChooseEntryValue { value };
    let saved = game.snapshot();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choice)
        .unwrap();
    let mut raw = game.clone();
    act(&mut raw, choice.clone());
    game.apply_index(owner, revision, index).unwrap();
    assert_eq!(game.snapshot(), raw.snapshot());
    assert_eq!(game.object_view(automaton).entry_choice, Some(value));
    assert_eq!(game.object_view(automaton).controller, owner);
    assert_eq!(game.object_view(bodyguard).zone, Zone::Battlefield);
    assert_eq!(game.object_view(bodyguard).controller, caster);
    assert_eq!(game.object_view(removal).zone, Zone::Graveyard);
    let delays = game.observe(caster).delayed_sacrifices;
    assert_eq!(delays.len(), 1);
    assert_eq!(delays[0].tokens, [game.object_ref(bodyguard)]);

    game.restore(&saved).unwrap();
    assert_eq!(
        game.apply_index(owner, revision, index),
        Err(Error::StaleRevision)
    );
    // Exercise a stale receipt with a new graveyard incarnation during the pause.
    game.move_object(bodyguard, Zone::Exile);
    game.move_object(bodyguard, Zone::Graveyard);
    assert_ne!(game.object_ref(bodyguard), graveyard);
    act(&mut game, choice);
    assert_eq!(game.object_view(automaton).entry_choice, Some(value));
    assert_eq!(game.object_view(bodyguard).zone, Zone::Graveyard);
    assert!(game.observe(caster).delayed_sacrifices.is_empty());
}

#[test]
fn a_death_observer_can_use_the_pre_death_controller_even_for_a_token() {
    let _scope = fixture_rules::activate(&[(card("Short Bow"), &WATCHER)]);
    let caster = Player::P0;
    let opponent = caster.other();
    let mut game = scenario(caster);
    put(&mut game, caster, "Short Bow", Zone::Battlefield);
    let creature = put(&mut game, caster, "Grizzly Bears", Zone::Battlefield);
    game.change_controller(game.object_ref(creature), opponent);
    let token = game.state.objects.len() as CardId;
    game.create_tokens(opponent, Card::from_catalogue_id(5258), 1, false);
    let before = game.state.players[opponent.index()].life;
    for (victim, pay) in [(creature, false), (token, true)] {
        let removal = put(&mut game, caster, "Murder", Zone::Hand);
        cast(&mut game, removal, Some(Target::Card(victim)));
        pass_pair(&mut game);
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(opponent));
        act(
            &mut game,
            if pay {
                Action::PayResolutionLife
            } else {
                Action::DeclineResolutionLife
            },
        );
        settle(&mut game);
    }
    assert_eq!(game.state.players[opponent.index()].life, before - 3);
    assert_eq!(game.object_view(creature).controller, caster);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(creature, CounterKind::Finality), 1);
    assert_eq!(game.state.objects[token as usize].zone, Zone::Outside);
}

#[test]
fn copying_the_death_trigger_keeps_the_captured_payer_and_changes_the_recipient() {
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Ability)),
            &[Instruction::CopyTargetAbility { group: 0 }],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(card("Short Bow"), &WATCHER), (card("Opt"), &COPY)]);
    let caster = Player::P0;
    let opponent = caster.other();
    let mut game = scenario(caster);
    put(&mut game, caster, "Short Bow", Zone::Battlefield);
    let creature = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let removal = put(&mut game, caster, "Murder", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(creature)));
    pass_pair(&mut game);
    let original = game.state.stack.last().unwrap().id;

    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(opponent));
    let copier = put(&mut game, opponent, "Opt", Zone::Hand);
    cast(&mut game, copier, Some(Target::Stack(original)));
    pass_pair(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.controller, opponent);
    assert_eq!(copy.event_player, Some(opponent));

    let mut poor = game.clone();
    poor.state.players[opponent.index()].life = 2;
    pass_pair(&mut poor);
    assert_eq!(poor.state.pending, Pending::Priority);
    assert_eq!(poor.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(poor.object_view(creature).controller, opponent);

    pass_pair(&mut game);
    assert_eq!(
        game.state.pending,
        Pending::ResolutionLife { player: opponent }
    );
    let saved = game.snapshot();
    let before = game.state.players[opponent.index()].life;
    assert_eq!(
        game.apply(caster, Action::PayResolutionLife),
        Err(Error::WrongActor)
    );
    assert_eq!(game.snapshot(), saved);
    let mut paid = game.clone();
    act(&mut paid, Action::PayResolutionLife);
    assert_eq!(paid.state.players[opponent.index()].life, before - 3);
    assert_eq!(paid.state.players[caster.index()].life, 20);
    assert_eq!(paid.object_view(creature).zone, Zone::Graveyard);

    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::DeclineResolutionLife)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(opponent, indexed.revision(), index)
        .unwrap();
    act(&mut game, Action::DeclineResolutionLife);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(game.object_view(creature).controller, opponent);
    assert_eq!(game.counter_count(creature, CounterKind::Finality), 1);
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.object_view(creature).zone, Zone::Graveyard);
}

#[test]
fn a_cast_entry_owns_x_and_collects_both_players_sacrifices_before_moving_them() {
    const SWEEP: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::SacrificeScaled {
                players: PlayerSet::Each,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 1,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: AmountValue::ChosenX,
            }],
        }],
        extras: &CardExtras {
            x_symbols: 2,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(card("Short Bow"), &SWEEP)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let yours = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let theirs = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Short Bow", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(player));
    let actions = [yours, theirs, second].map(|id| Action::Sacrifice {
        object: game.object_ref(id),
    });
    act(&mut game, actions[0].clone());
    assert_eq!(game.actor(), Some(opponent));
    act(&mut game, actions[1].clone());
    for id in [yours, theirs, second] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
    act(&mut game, actions[2].clone());
    for id in [yours, theirs, second] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
}

#[test]
fn attached_death_returns_only_that_opposing_card_with_an_entry_counter() {
    const AURA: CardRules = CardRules {
        effect: Effect::Aura(CREATURE),
        aura: Some(AuraSpec {
            kinds: 1,
            relation: -1,
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 0,
                    toughness: 0,
                },
                keywords: Keywords::NONE,
            },
        }),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::AttachedCreatureDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDeathCardWithCounters {
                under_controller: true,
                tapped: false,
                counter: CounterKind::PlusOne,
                amount: 1,
            }],
        }],
        ..CardRules::EMPTY
    };
    const BARRIER: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CounterProhibition(1)],
        }],
        ..CardRules::EMPTY
    };

    let aura_card = card("Minion's Return");
    let barrier = card("Short Bow");
    let _scope = fixture_rules::activate(&[(aura_card, &AURA), (barrier, &BARRIER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut root = scenario(player);
    let creature = put(&mut root, opponent, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut root, opponent, "Grizzly Bears", Zone::Graveyard);
    let aura = spawn(&mut root, player, aura_card, Zone::Hand);
    let murder = put(&mut root, player, "Murder", Zone::Hand);
    cast(&mut root, aura, Some(Target::Card(creature)));
    settle(&mut root);
    let aura_source = root.object_ref(aura);
    assert_eq!(
        root.object_view(aura).attached_to,
        Some(root.object_ref(creature))
    );
    cast(&mut root, murder, Some(Target::Card(creature)));
    pass_pair(&mut root);
    let graveyard = root.object_ref(creature);
    assert_eq!(root.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(root.object_view(aura).zone, Zone::Graveyard);
    let trigger = root.state.stack.last().unwrap();
    assert_eq!(trigger.source.unwrap().object, aura_source);
    assert_eq!(trigger.controller, player);
    assert!(trigger.targets.is_empty());

    let mut stale = root.clone();
    stale.move_object(creature, Zone::Battlefield);
    stale.move_object(creature, Zone::Graveyard);
    assert_ne!(stale.object_ref(creature), graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(creature).zone, Zone::Graveyard);

    let mut prohibited = root.clone();
    spawn(&mut prohibited, opponent, barrier, Zone::Battlefield);
    for (mut game, counters) in [(root, 1), (prohibited, 0)] {
        let saved = game.snapshot();
        let revision = game.revision();
        let pass = game
            .legal_actions()
            .iter()
            .position(|a| *a == Action::Pass)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(indexed.actor().unwrap(), revision, pass)
            .unwrap();
        act(&mut game, Action::Pass);
        settle(&mut indexed);
        settle(&mut game);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&saved).unwrap();
        assert_eq!(indexed.object_ref(creature), graveyard);
        let returned = game.object_view(creature);
        assert_eq!(returned.zone, Zone::Battlefield);
        assert_eq!((returned.owner, returned.controller), (opponent, player));
        assert!(!returned.tapped);
        assert_eq!(game.counter_count(creature, CounterKind::PlusOne), counters);
        assert_eq!(game.object_view(other).zone, Zone::Graveyard);
    }
}
