pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(3)]),
    activated: &[ActivatedAbility::cycling_with(
        generic(1),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Island"),
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
