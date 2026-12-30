pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may(1),
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true)),
        ]),
        TriggeredAbility::dies(&[Instruction::may(1), Instruction::draw(1)]),
    ],
    ..CardRules::EMPTY
};
