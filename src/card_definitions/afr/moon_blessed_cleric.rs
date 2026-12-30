pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::search(SearchSpec {
            filter: SearchFilter::Enchantment,
            maximum: 1,
            destination: SearchDestination::Top,
            tapped: false,
            reveal: true,
        }),
    ])],

    ..CardRules::EMPTY
};
