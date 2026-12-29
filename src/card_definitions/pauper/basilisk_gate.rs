pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    tap: true,
                    ..ActivationCost::mana(generic(2))
                },
                one(TargetRule::CREATURE),
                &[Instruction::Grow {
                    subject: Subject::Targets,
                    amount: AmountValue::Stat(StatValue::Count(CountFilter {
                        subtype: Some("Gate"),
                        ..CountFilter::controlled(LAND_KIND)
                    })),
                    power: 1,
                    toughness: 1,
                }],
            )
        },
    ],
    ..CardRules::EMPTY
};
