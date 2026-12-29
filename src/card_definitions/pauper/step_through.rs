pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::exactly(2, TargetRule::CREATURE),
        &[Instruction::RETURN_TO_HAND],
    ),
    activated: &[ActivatedAbility::cycling_with(
        generic(2),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Wizard"),
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
