pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::CONTROLLER_LANDS, 7),
            ..ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::colorless(2),
                quality: &ManaQuality::restricted(ManaRestriction::SpellColorCount(
                    ColorCount::Exactly(0),
                )),
            })])
        },
    ],
    ..CardRules::EMPTY
};
