pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::CommittedCrime),
        &[Instruction::Untap(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
