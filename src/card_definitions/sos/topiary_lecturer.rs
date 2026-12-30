// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::INCREMENT],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::SourcePower { color: 4 },
    )])],
    ..CardRules::EMPTY
};
