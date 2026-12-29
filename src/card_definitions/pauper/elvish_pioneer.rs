pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::PutHandFilteredTapped {
            filter: SearchFilter::BasicLand,
            skip: 0,
        },
    ])],
    ..CardRules::EMPTY
};
