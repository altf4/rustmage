// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Eerie,
        &[
            Instruction::IfThisAbilityResolutionNumber { number: 1, skip: 1 },
            Instruction::surveil(2),
            Instruction::IfThisAbilityResolutionNumber { number: 2, skip: 1 },
            Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::IfThisAbilityResolutionNumber { number: 3, skip: 1 },
            Instruction::ChooseGraveyardReturnFromEither,
        ],
    )],
    ..CardRules::EMPTY
};
