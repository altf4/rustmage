pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWhileSaddled,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::AllOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Plains")]),
            1,
        ))],
    )],
    activated: &[ActivatedAbility::saddle::<2>()],
    keywords: Keywords::LIFELINK,
    ..CardRules::EMPTY
};
