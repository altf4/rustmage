pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Choice {
                mask: colors::WHITE | colors::BLACK | colors::RED,
                amount: 1,
            },
            quality: &ManaQuality::restricted(ManaRestriction::SpellSubtypeAny(&[
                "Knight",
                "Equipment",
            ])),
        })]),
    ],
    ..CardRules::EMPTY
};
