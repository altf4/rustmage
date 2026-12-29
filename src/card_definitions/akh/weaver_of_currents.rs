// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::colorless(2),
    )])],
    ..CardRules::EMPTY
};
