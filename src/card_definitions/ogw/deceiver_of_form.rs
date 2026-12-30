pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[
            Instruction::RevealTopIfCreature { skip: 2 },
            Instruction::may(1),
            Instruction::CopyRevealedTopToOtherCreaturesUntilEnd,
            Instruction::MayBottomRevealedTop,
        ],
    )],
    ..CardRules::EMPTY
};
