pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtDamageToOpponent,
        targets: TargetPlan::NONE,
        program: &[Instruction::sacrifice(
            PlayerSet::Controller,
            SacrificeFilter::LAND,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
