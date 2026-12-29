pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Union(&[
            TargetRule::PLAYER,
            TargetRule::PLANESWALKER,
        ])),
        program: &[Instruction::damage(1)],
    }],
    activated: &[ActivatedAbility::TAP_COLORLESS],
    ..CardRules::EMPTY
};
