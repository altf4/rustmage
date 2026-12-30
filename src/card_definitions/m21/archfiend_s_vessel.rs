pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersFromOrCastFromYourGraveyard,
        &[
            Instruction::ExileBattlefieldSourceOrSkip(1),
            Instruction::create_tokens(Card(9837), 1),
        ],
    )],
    ..CardRules::EMPTY
};
