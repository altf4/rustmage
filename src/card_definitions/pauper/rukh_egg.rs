pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    triggers: &[
        TriggeredAbility::dies(&[Instruction::ScheduleStep {
            step: TriggerStep::End,
            relation: CastRelation::Any,
            ability: 1,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::create_tokens(Card(15999), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
