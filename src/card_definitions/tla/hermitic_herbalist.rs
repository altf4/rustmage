const UNRESTRICTED: ActivatedAbility = ActivatedAbility::TAP_ANY_COLOR;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[
        UNRESTRICTED,
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Combination {
                    mask: 31,
                    amount: 2,
                },
                quality: &ManaQuality {
                    restriction: ManaRestriction::SpellSubtype("Lesson"),
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            })],
            ..UNRESTRICTED
        },
    ],
    ..CardRules::EMPTY
};
