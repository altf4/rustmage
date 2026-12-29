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
            Instruction::schedule_next(TriggerStep::End, 0),
        ],
    )],
    ..CardRules::EMPTY
};
