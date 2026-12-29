pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::CountWithColors {
                filter: CountFilter::battlefield(CastRelation::Opponent, CREATURE_KIND),
                mask: 4,
            }),
        )],
    }],
    ..CardRules::EMPTY
};
