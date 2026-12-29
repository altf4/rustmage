pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersIfCast,
            &[Instruction::ExileEachLibraryExceptBottomFaceDown(6)],
        ),
        TriggeredAbility::untargeted(TriggerCondition::YOUR_UPKEEP, &[Instruction::draw(1)]),
    ],
    ..CardRules::EMPTY
};
