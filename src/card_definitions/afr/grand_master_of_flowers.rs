const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(7),
    toughness: Some(7),
    own_turn: false,
    condition: Some(StatValue::AtLeast {
        value: &StatValue::SourceCounters(CounterKind::Loyalty),
        minimum: 7,
    }),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::Filtered {
                        base: &TargetRule::Creature,
                        predicate: &TargetPredicate::WithoutKeyword(Keywords::FIRST_STRIKE),
                    },
                    predicate: &TargetPredicate::WithoutKeyword(Keywords::DOUBLE_STRIKE),
                },
                predicate: &TargetPredicate::WithoutKeyword(Keywords::VIGILANCE),
            }),
            program: &[Instruction::PreventTargetAttackAndBlockUntilNextTurn],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::SearchRequiredLibraryAndOrGraveyardToHand(
                SearchFilter::Name("Monk of the Open Hand"),
            )],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceCounterCreature {
                own_turn: false,
                kind: CounterKind::Loyalty,
                minimum: 7,
                form: SourceCreatureForm::Creature,
                subtypes: &["Dragon", "God"],
                keywords: Keywords::FLYING.union(Keywords::INDESTRUCTIBLE),
            },
            StaticAbilityFragment::BaseStatSetter(0, BASE),
        ],
    }],
    extras: &CardExtras {
        starting_loyalty: 3,
        base_stat_setter: Some(BASE),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
