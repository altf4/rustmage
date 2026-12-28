pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    }],
    ..CardRules::EMPTY
};
