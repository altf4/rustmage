use crate::support::*;
use rustmage_core::cards::authored::{CardRules, object, one};
use rustmage_core::{cards::*, engine::*};

const TOKEN: Card = Card::from_catalogue_id(5328);
const DESTROY: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(16)),
        &[
            Instruction::DestroyThenRememberIfControlled,
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::CreateTokens {
                token: TOKEN,
                amount: 3,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
const MANA: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 0, 0, 1, 1, 0]),
            quality: &ManaQuality {
                restriction: ManaRestriction::CreatureSpellsOrActivations,
                retention: ManaRetention::Step,
                spell_bonus: ManaSpellBonus::None,
            },
        })],
    ),
    ..CardRules::EMPTY
};
const ACTIVATION: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    cycling: false,
    exhaust: false,
    guard: ActivationGuard::Always,
    once_per_turn: false,
    origin: ActivationOrigin::Battlefield,
    program: &[],
    sorcery: false,
    targets: TargetPlan::NONE,
};
const RETURN: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[Instruction::ResolveDelayedReturn],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            exile_self: true,
            ..ActivationCost::ZERO
        },
        targets: one(object(1 | 16)),
        program: &[Instruction::DelayTargetEvent {
            event: DelayedTargetEvent::DiesOnce,
            ability: 0,
        }],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
const PAID: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        colored: [0, 0, 0, 1, 0, 0],
        mana_component: true,
        ..ActivationCost::ZERO
    },
    program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ..ACTIVATION
};
const CREATURE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        PAID,
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Sacrifice,
                    filter: SacrificeFilter {
                        source_only: true,
                        kinds: 1,
                        keywords: Keywords::NONE,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                }),
                ..PAID.cost
            },
            ..PAID
        },
    ],
    ..CardRules::EMPTY
};
const ARTIFACT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[PAID],
    ..CardRules::EMPTY
};

fn token_count(game: &Game, player: Player) -> usize {
    game.observe(player)
        .objects
        .iter()
        .filter(|object| {
            object.zone == Zone::Battlefield && object.controller == player && object.card == TOKEN
        })
        .count()
}

#[test]
fn destruction_followup_checks_effective_control_even_when_destruction_fails() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &DESTROY)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let artifact = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
        let spell = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(artifact)));
        let saved = game.snapshot();
        let mut opponent_controls = game.clone();
        settle(&mut opponent_controls);
        assert_eq!(token_count(&opponent_controls, player), 0);
        assert_eq!(
            opponent_controls.object_view(artifact).zone,
            Zone::Graveyard
        );

        game.record_control(game.object_ref(artifact), player, None);
        game.grant_keyword_effects(
            &[artifact],
            game.object_ref(spell),
            Keywords::INDESTRUCTIBLE,
        );
        settle(&mut game);
        assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
        assert_eq!(token_count(&game, player), 3);

        game.restore(&saved).unwrap();
        game.move_object(artifact, Zone::Exile);
        settle(&mut game);
        assert_eq!(token_count(&game, player), 0);
    }
}

#[test]
fn creature_restricted_mana_can_fund_casting_and_activation_but_no_noncreature_cost() {
    let artifact = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &MANA),
        (Card::HillGiant, &CREATURE),
        (artifact, &ARTIFACT),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let creature = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let artifact = spawn(&mut game, player, artifact, Zone::Battlefield);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        let elf = put(&mut game, player, "Llanowar Elves", Zone::Hand);
        let red_spell = put(&mut game, player, "Shock", Zone::Hand);
        let cycler = put(&mut game, player, "Cragsmasher Yeti", Zone::Hand);
        game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
        cast(&mut game, spell, None);
        settle(&mut game);
        let actions = game.legal_actions();
        assert!(actions.iter().any(|action| matches!(action,
            Action::AnnounceCast { card } | Action::Cast { card, .. } if *card == elf
        )));
        assert!(!actions.iter().any(|action| matches!(action,
            Action::AnnounceCast { card } | Action::Cast { card, .. } if *card == red_spell
        )));
        assert!(actions.iter().any(|action| matches!(action,
            Action::AnnounceActivate { card, ability: 0, .. } | Action::Activate { card, ability: 0, .. } if *card == creature
        )));
        assert!(!actions.iter().any(|action| matches!(action,
            Action::AnnounceActivate { card, ability: 0, .. } | Action::Activate { card, ability: 0, .. } if *card == artifact
        )));
        assert!(!actions.iter().any(|action| matches!(action,
            Action::AnnounceActivate { card, ability: 0, .. } | Action::Activate { card, ability: 0, .. } if *card == cycler
        )));
        let mut cast_branch = game.clone();
        cast(&mut cast_branch, elf, None);
        settle(&mut cast_branch);
        assert_eq!(cast_branch.object_view(elf).zone, Zone::Battlefield);
        let mut sacrificed_first = game.clone();
        act(
            &mut sacrificed_first,
            Action::AnnounceActivate {
                card: creature,
                ability: 1,
                counter_payment: Counters::default(),
            },
        );
        let object = sacrificed_first.object_ref(creature);
        act(
            &mut sacrificed_first,
            Action::ChooseAdditionalCost { object },
        );
        pay(&mut sacrificed_first);
        assert_eq!(sacrificed_first.object_view(creature).zone, Zone::Graveyard);
        settle(&mut sacrificed_first);
        assert_eq!(sacrificed_first.state.players[player.index()].life, 21);

        act(
            &mut game,
            Action::AnnounceActivate {
                card: creature,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 21);
    }
}

#[test]
fn watched_artifact_returns_untapped_to_owner_only_from_its_exact_graveyard_arrival() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RETURN)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let artifact = put(
            &mut game,
            player.other(),
            "Prophetic Prism",
            Zone::Battlefield,
        );
        game.record_control(game.object_ref(artifact), player, None);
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
                target: Target::Card(artifact),
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        settle(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Exile);
        let before = game.snapshot();
        let old = game.object_ref(artifact);
        game.move_object(artifact, Zone::Graveyard);
        game.give_priority();
        game.prepare_triggers();
        let grave = game.object_ref(artifact);
        let saved = game.snapshot();
        settle(&mut game);
        assert_ne!(game.object_ref(artifact), grave);
        assert_ne!(game.object_ref(artifact), old);
        assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
        assert_eq!(game.object_view(artifact).controller, player.other());
        assert!(!game.object_view(artifact).tapped);

        game.restore(&saved).unwrap();
        game.move_object(artifact, Zone::Exile);
        settle(&mut game);
        assert_eq!(game.object_view(artifact).zone, Zone::Exile);

        game.restore(&before).unwrap();
        game.move_object(artifact, Zone::Exile);
        game.move_object(artifact, Zone::Battlefield);
        game.move_object(artifact, Zone::Graveyard);
        game.give_priority();
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    }
}
