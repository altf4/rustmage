const RESTRICTED_RED: ManaProduction = ManaProduction::Tagged {
    production: &ManaProduction::colored(ChoiceColor::Red, 1),
    quality: &ManaQuality::restricted(ManaRestriction::SpellSubtypeAny(&["Elemental", "Chandra"])),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        RESTRICTED_RED,
    )])],
    ..CardRules::EMPTY
};
