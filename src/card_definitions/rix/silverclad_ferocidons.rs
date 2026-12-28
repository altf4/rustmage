pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamaged,
        targets: TargetPlan::NONE,
        program: &[Instruction::sacrifice(
            PlayerSet::Opponent,
            SacrificeFilter::ANY,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
