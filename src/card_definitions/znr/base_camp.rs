const COLORLESS: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        COLORLESS,
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::any_color(1),
                quality: &ManaQuality {
                    restriction: ManaRestriction::AnySubtypeSpellOrBattlefieldActivation(&[
                        "Cleric", "Rogue", "Warrior", "Wizard",
                    ]),
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            })],
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
