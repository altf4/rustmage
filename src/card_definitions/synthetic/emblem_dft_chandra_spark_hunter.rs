// Chandra's command-zone emblem.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_ARTIFACT_ENTERS,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(3)],
    }],
    ..CardRules::EMPTY
};
