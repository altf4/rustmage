//! A gained lore-based ability sets both base stats at its animation timestamp.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const MYTH: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Lore,
            1,
        )],
    )],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::mana(ManaCost::WHITE),
            program: &[Instruction::AnimateSourceWithAbility {
                spec: &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Additional(&["Monk", "Avatar"]),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
                kind: SelfGrantedAbilityKind::SourceCounterStats(CounterKind::Lore),
            }],
            targets: TargetPlan::NONE,
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cycling: false,
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
        },
        ActivatedAbility {
            cost: ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White])),
            program: &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Lore,
                1,
            )],
            targets: TargetPlan::NONE,
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cycling: false,
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
        },
    ],
    ..CardRules::EMPTY
};

const SET_FORM: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::SetColors {
                subject: Subject::Targets,
                colors: ColorValue::Fixed(1 << ChoiceColor::Blue.index()),
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::SetBaseStats {
                subject: Subject::Targets,
                power: Some(4),
                toughness: Some(6),
            },
        ],
    ),
    ..CardRules::EMPTY
};

const BLANK: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::RemoveAbilities {
            subject: Subject::Targets,
            duration: AnimationDuration::EndOfTurn,
        }],
    ),
    ..CardRules::EMPTY
};

fn activate(game: &mut Game, card: CardId, slot: u16) {
    choose(game, |action| {
        matches!(
            action,
            Action::Activate { card: source, ability, .. }
                | Action::AnnounceActivate { card: source, ability, .. }
                if *source == card && *ability == slot
        )
    });
    if game.state.announcing.is_some() {
        pay(game);
    }
    settle(game);
}

#[test]
fn lore_animation_is_live_and_refreshes_its_shared_timestamp() {
    let myth = Card::from_name("Glorious Anthem").unwrap();
    let fixed = Card::from_name("Opt").unwrap();
    let blank = Card::from_name("Unsummon").unwrap();
    let _fixture = fixture_rules::activate(&[(myth, &MYTH), (fixed, &SET_FORM), (blank, &BLANK)]);
    let controller = Player::P0;
    let mut game = scenario(controller);
    let source = spawn(&mut game, controller, myth, Zone::Battlefield);
    let object = game.object_ref(source);
    let fixed_spell = spawn(&mut game, controller, fixed, Zone::Hand);
    let blank_spell = spawn(&mut game, controller, blank, Zone::Hand);

    let mut zero = game.clone();
    activate(&mut zero, source, 0);
    assert_eq!(zero.object_view(source).zone, Zone::Graveyard);

    game.set_counters(source, Counters::of(CounterKind::Lore, 2));
    activate(&mut game, source, 0);
    assert_eq!(
        game.current_kinds(source) & (CREATURE_KIND | ENCHANTMENT_KIND),
        CREATURE_KIND | ENCHANTMENT_KIND
    );
    assert!(game.has_subtype(source, "Monk"));
    assert!(game.has_subtype(source, "Avatar"));
    assert_eq!(stats(&game, source), (2, 2));
    activate(&mut game, source, 1);
    assert_eq!(stats(&game, source), (3, 3));

    cast(&mut game, fixed_spell, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Lore), 4);
    assert_eq!(stats(&game, source), (4, 6));
    activate(&mut game, source, 0);
    assert_eq!(stats(&game, source), (4, 4));
    assert_eq!(
        game.object_view(source).colors,
        1 << ChoiceColor::Blue.index()
    );

    game.state.players[controller.index()].mana = [8; 6];
    activate(&mut game, source, 1);
    assert_eq!(stats(&game, source), (5, 5));
    cast(&mut game, blank_spell, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Lore), 6);
    assert_eq!(stats(&game, source), (4, 6));
    assert_eq!(game.object_ref(source), object);

    let turn = game.state.turn;
    for _ in 0..50 {
        if game.state.turn != turn {
            break;
        }
        let action = match game.state.pending {
            Pending::Attackers => Action::FinishAttackers,
            Pending::Blockers => Action::FinishBlockers,
            Pending::Priority => Action::Pass,
            ref other => panic!("unexpected cleanup decision {other:?}"),
        };
        act(&mut game, action);
    }
    assert_ne!(game.state.turn, turn);
    assert_eq!(game.object_ref(source), object);
    assert_eq!(game.current_kinds(source), ENCHANTMENT_KIND);
    assert_eq!(game.counter_count(source, CounterKind::Lore), 6);
}
