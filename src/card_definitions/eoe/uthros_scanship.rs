const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(4),
    toughness: Some(4),
    own_turn: false,
    condition: Some(StatValue::AtLeast {
        value: &StatValue::SourceCounters(CounterKind::Charge),
        minimum: 8,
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
                minimum: 8,
                form: SourceCreatureForm::AddCreature,
                subtypes: &[],
                keywords: Keywords::FLYING,
            },
            StaticAbilityFragment::BaseStatSetter(BASE),
        ],
    }],
    triggers: &[TriggeredAbility::enters(&[
        Instruction::draw(2),
        Instruction::discard(1),
    ])],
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
