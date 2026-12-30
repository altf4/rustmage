pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    }],
    activated: &[ActivatedAbility::TAP_COLORLESS],
    ..CardRules::EMPTY
};
