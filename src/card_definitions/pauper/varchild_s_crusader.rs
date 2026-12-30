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
            Instruction::schedule_next(TriggerStep::End, 0),
        ],
    )],
    ..CardRules::EMPTY
};
