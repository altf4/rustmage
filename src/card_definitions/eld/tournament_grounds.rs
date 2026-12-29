const COLORLESS: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        COLORLESS,
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Choice {
                    mask: colors::WHITE | colors::BLACK | colors::RED,
                    amount: 1,
                },
                quality: &ManaQuality::restricted(ManaRestriction::SpellSubtypeAny(&[
                    "Knight",
                    "Equipment",
                ])),
            })],
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
