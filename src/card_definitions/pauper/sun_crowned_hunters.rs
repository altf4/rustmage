pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamaged,
        targets: one(TargetRule::Union(&[
            TargetRule::OPPONENT,
            object(PLANESWALKER_KIND),
        ])),
        program: &[Instruction::damage(3)],
    }],
    ..CardRules::EMPTY
};
