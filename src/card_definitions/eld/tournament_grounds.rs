const COLORLESS: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        COLORLESS,
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Choice {
                    mask: 1 | 4 | 8,
                    amount: 1,
                },
                quality: &ManaQuality {
                    restriction: ManaRestriction::SpellSubtypeAny(&["Knight", "Equipment"]),
                    retention: ManaRetention::Step,
                    spell_bonus: ManaSpellBonus::None,
                },
            })],
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
