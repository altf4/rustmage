pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::dies(&[Instruction::search(
        SearchSpec::reveal_to_hand(SearchFilter::CreaturePowerOrToughnessAtLeast(6), 1),
    )])],
    ..CardRules::EMPTY
};
