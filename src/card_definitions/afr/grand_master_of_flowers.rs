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
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(1),
                one(TargetRule::Filtered {
                    base: &TargetRule::Filtered {
                        base: &TargetRule::Filtered {
                            base: &TargetRule::CREATURE,
                            predicate: &TargetPredicate::WithoutKeyword(Keywords::FIRST_STRIKE),
                        },
                        predicate: &TargetPredicate::WithoutKeyword(Keywords::DOUBLE_STRIKE),
                    },
                    predicate: &TargetPredicate::WithoutKeyword(Keywords::VIGILANCE),
                }),
                &[Instruction::PreventTargetAttackAndBlockUntilNextTurn],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[Instruction::SearchRequiredLibraryAndOrGraveyardToHand(
                    SearchFilter::Name("Monk of the Open Hand"),
                )],
            )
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
            StaticAbilityFragment::BaseStatSetter(BASE),
        ],
    }],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
