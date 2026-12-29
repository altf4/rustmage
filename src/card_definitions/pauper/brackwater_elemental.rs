pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksOrBlocks,
            &[Instruction::ScheduleStep {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                ability: 1,
            }],
        ),
        TriggeredAbility::untargeted(TriggerCondition::Reflexive, &[Instruction::SacrificeSource]),
    ],
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Blue],
    ))],
    ..CardRules::EMPTY
};
