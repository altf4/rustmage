// Complete Oracle behavior, checked against pinned XMage or official release notes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YouAttack,
        &[Instruction::create_tapped_tokens(Card(6009), 1)],
    )],
    ..CardRules::EMPTY
};
