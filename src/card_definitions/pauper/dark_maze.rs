pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::ExileBattlefieldSource],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::ZERO),
        &[
            Instruction::AttackWithoutDefenderThisTurn,
            Instruction::ScheduleStep {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                ability: 0,
            },
        ],
    )],
    ..CardRules::EMPTY
};
