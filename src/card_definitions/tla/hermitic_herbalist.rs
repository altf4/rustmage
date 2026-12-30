pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Combination {
                mask: colors::ALL,
                amount: 2,
            },
            quality: &ManaQuality::restricted(ManaRestriction::SpellSubtype("Lesson")),
        })]),
    ],
    ..CardRules::EMPTY
};
