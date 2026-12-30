pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::PutCountersOnCreaturesThatAttackedThisTurn {
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO.with_self_sacrifice(),
        &[Instruction::grant_group(
            BattlefieldGroup::YOUR_CREATURES,
            Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
        )],
    )],
    ..CardRules::EMPTY
};
