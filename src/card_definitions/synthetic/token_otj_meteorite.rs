// Exact token created by Roxanne, Starfall Savant.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(2)],
    }],
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    ..CardRules::EMPTY
};
