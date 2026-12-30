// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::REACH,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::TapSourcePowerChoice { mask: colors::ALL },
    )])],

    ..CardRules::EMPTY
};
