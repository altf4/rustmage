pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::search_required(
        SearchSpec {
            filter: SearchFilter::Any,
            maximum: 1,
            destination: SearchDestination::Graveyard,
            tapped: false,
            reveal: false,
        },
    )])],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
