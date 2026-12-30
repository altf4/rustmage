// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::If {
                guard: StepGuard::OpponentHasMoreCardsInHand,
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5296), 1),
        ],
    )],
    ..CardRules::EMPTY
};
