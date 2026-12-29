pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(2)),
            &[Instruction::grow(Subject::Source, 1, -1)],
        ),
        ActivatedAbility::cycling_with(
            generic(2),
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::BasicLand,
                1,
            ))],
        ),
    ],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
