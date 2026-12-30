// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::affect_group(
        BattlefieldGroup::OPPOSING_CREATURES,
        BattlefieldGroupEffect::Tap,
    )])],
    ..CardRules::EMPTY
};
