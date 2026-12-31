const SIZE: StatExpr = StatExpr {
    value: StatValue::CONTROLLER_CREATURES,
    multiplier: 1,
    offset: 0,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DynamicStats {
            power: Some(SIZE),
            toughness: Some(SIZE),
        })],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(1),
                filter: SacrificeFilter {
                    subtype: Some("Ally"),
                    other: true,
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::ZERO
        },
        &[Instruction::ChooseGrantKeywords {
            subject: Subject::Source,
            choices: &[
                Keywords::FIRST_STRIKE,
                Keywords::VIGILANCE,
                Keywords::TRAMPLE,
            ],
        }],
    )],
    ..CardRules::EMPTY
};
