const UNRESTRICTED: ActivatedAbility = ActivatedAbility::TAP_ANY_COLOR;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[
        UNRESTRICTED,
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Combination {
                    mask: colors::ALL,
                    amount: 2,
                },
                quality: &ManaQuality::restricted(ManaRestriction::SpellSubtype("Lesson")),
            })],
            ..UNRESTRICTED
        },
    ],
    ..CardRules::EMPTY
};
