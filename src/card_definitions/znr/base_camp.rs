const COLORLESS: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        COLORLESS,
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::any_color(1),
                quality: &ManaQuality::restricted(
                    ManaRestriction::AnySubtypeSpellOrBattlefieldActivation(&[
                        "Cleric", "Rogue", "Warrior", "Wizard",
                    ]),
                ),
            })],
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
