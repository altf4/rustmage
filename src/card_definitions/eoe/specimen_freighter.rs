const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(4),
    toughness: Some(7),
    own_turn: false,
    condition: Some(StatValue::AtLeast {
        value: &StatValue::SourceCounters(CounterKind::Charge),
        minimum: 9,
    }),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceCounterCreature {
                own_turn: false,
                kind: CounterKind::Charge,
                minimum: 9,
                form: SourceCreatureForm::AddCreature,
                subtypes: &[],
                keywords: Keywords::FLYING,
            },
            StaticAbilityFragment::BaseStatSetter(BASE),
        ],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(
                2,
                TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::WithoutSubtype("Spacecraft"),
                },
            ),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::at_least(StatValue::SourceCounters(CounterKind::Charge), 9),
                event: &TriggerCondition::SelfAttacksDefendingPlayer,
            },
            &[Instruction::mill(PlayerSet::EventPlayer, 4)],
        ),
    ],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(1),
                    filter: SacrificeFilter::OTHER_CREATURE,
                }),
                ..ActivationCost::ZERO
            },
            &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Charge,
                amount: AmountValue::TappedCostCreaturePower,
            }],
        )
    }],
    ..CardRules::EMPTY
};
