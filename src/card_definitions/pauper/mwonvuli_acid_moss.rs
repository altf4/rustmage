pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(2)),
        &[
            Instruction::Destroy,
            Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::Subtype("Forest"),
                1,
                true,
            )),
        ],
    ),
    ..CardRules::EMPTY
};
