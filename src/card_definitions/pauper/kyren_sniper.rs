pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: one(TargetRule::Union(&[
            TargetRule::PLAYER,
            object(PLANESWALKER_KIND),
        ])),
        program: &[Instruction::may(1), Instruction::damage(1)],
    }],
    ..CardRules::EMPTY
};
