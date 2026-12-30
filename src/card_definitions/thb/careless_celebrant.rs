pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::opposing_permanent(
            CREATURE_KIND | PLANESWALKER_KIND,
        )),
        program: &[Instruction::damage(2)],
    }],
    ..CardRules::EMPTY
};
