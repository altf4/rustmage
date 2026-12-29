pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::colored(ChoiceColor::Blue, 1),
            quality: &ManaQuality::restricted(
                ManaRestriction::EnchantmentSpellOrUnlockDoorOrFaceUp,
            ),
        },
    )])],
    ..CardRules::EMPTY
};
