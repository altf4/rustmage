pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(2)).with_self_sacrifice(),
            &[
                Instruction::IfResolvedStatAtLeast {
                    value: ResolvedStatValue::Stat(StatValue::Count(CountFilter::controlled(
                        ARTIFACT_KIND,
                    ))),
                    minimum: 1,
                    skip: 1,
                },
                Instruction::draw(1),
                Instruction::IfResolvedStatAtLeast {
                    value: ResolvedStatValue::Stat(StatValue::Count(CountFilter::controlled(
                        ENCHANTMENT_KIND,
                    ))),
                    minimum: 1,
                    skip: 1,
                },
                Instruction::draw(1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
