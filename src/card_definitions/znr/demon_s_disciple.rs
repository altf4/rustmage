pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::sacrifice(
            PlayerSet::Each,
            SacrificeFilter {
                kinds: CREATURE_KIND | PLANESWALKER_KIND,
                ..SacrificeFilter::ANY
            },
            1,
        )],
    }],
    ..CardRules::EMPTY
};
