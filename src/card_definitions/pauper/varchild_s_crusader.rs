pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::SacrificeSource],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::ZERO),
        &[
            Instruction::OnlyBlockedBySubtypeThisTurn {
                subject: Subject::Source,
                subtype: "Wall",
            },
            Instruction::ScheduleStep {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                ability: 0,
            },
        ],
    )],
    ..CardRules::EMPTY
};
