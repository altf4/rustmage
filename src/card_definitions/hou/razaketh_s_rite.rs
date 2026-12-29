const TUTOR: Instruction = Instruction::search_required(SearchSpec {
    filter: SearchFilter::Any,
    maximum: 1,
    destination: SearchDestination::Hand,
    tapped: false,
    reveal: false,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[TUTOR]),
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        0,
        &[ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};
