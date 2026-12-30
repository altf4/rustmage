pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(
                ManaRestriction::AnySubtypeSpellOrBattlefieldActivation(&[
                    "Cleric", "Rogue", "Warrior", "Wizard",
                ]),
            ),
        })]),
    ],
    ..CardRules::EMPTY
};
