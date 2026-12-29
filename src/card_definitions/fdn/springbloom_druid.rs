pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may_sacrifice(SacrificeFilter::LAND, 1),
        Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 2, true)),
    ])],
    ..CardRules::EMPTY
};
