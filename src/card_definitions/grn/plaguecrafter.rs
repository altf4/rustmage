pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::EachPlayerSacrificesOneOfKindsElseDiscards(
            CREATURE_KIND | PLANESWALKER_KIND,
        )],
    }],
    ..CardRules::EMPTY
};
