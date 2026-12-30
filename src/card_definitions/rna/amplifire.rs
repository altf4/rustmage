// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::RevealUntilCreatureSetSourceBaseUntilNextTurn { multiplier: 2 }],
    )],
    ..CardRules::EMPTY
};
