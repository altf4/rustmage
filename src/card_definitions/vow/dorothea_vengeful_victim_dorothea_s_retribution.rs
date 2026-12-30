pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksOrBlocks,
        &[Instruction::SacrificeSourceAtEndCombat],
    )],
    extras: &CardExtras {
        disturb_cost: Some(ManaCost::with_symbols(
            1,
            &[ChoiceColor::White, ChoiceColor::Blue],
        )),
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
