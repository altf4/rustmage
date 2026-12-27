pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksWithAtLeastOtherCreatures(2),
        targets: one(TargetRule::Any),
        program: &[Instruction::Damage(1)],
    }],
    ..CardRules::EMPTY
};
