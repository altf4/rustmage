pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(10, 10),
    triggers: &[
        TriggeredAbility::dies(&[Instruction::ScheduleStep {
            step: TriggerStep::End,
            relation: CastRelation::Any,
            ability: 1,
            this_turn_only: false,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::affect_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Each,
                    kinds: 0,
                },
                BattlefieldGroupEffect::Destroy,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
