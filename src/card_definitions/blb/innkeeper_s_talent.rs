// Direct typed behavior from complete pinned Oracle and XMage sources.
const DOUBLE: ReplacementSpec = ReplacementSpec::DoubleCountersPlacedByController {
    condition: StatValue::SourceClassLevelAtLeast(3),
};
const LEVEL: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::ClassLevelExactly(1),
    sorcery: true,
    ..ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green])),
        &[Instruction::GainClassLevel(2)],
    )
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::Ward),
            &[Instruction::counter_unless_pay::<1>(
                CounterSubject::Related,
            )],
        ),
    ],
    activated: &[
        LEVEL,
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            cost: ActivationCost {
                generic: 3,
                ..LEVEL.cost
            },
            program: &[Instruction::GainClassLevel(3)],
            ..LEVEL
        },
    ],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::CounterBearingPermanentWard {
                condition: StatValue::SourceClassLevelAtLeast(2),
                ability: 1,
            }],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE)],
        },
    ],
    ..CardRules::EMPTY
};
