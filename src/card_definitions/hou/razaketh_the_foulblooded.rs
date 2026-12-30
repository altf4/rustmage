const TUTOR: Instruction = Instruction::search_required(SearchSpec {
    filter: SearchFilter::Any,
    maximum: 1,
    destination: SearchDestination::Hand,
    tapped: false,
    reveal: false,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            life: 2,
            ..ActivationCost::ZERO
        },
        &[TUTOR],
    )],
    ..CardRules::EMPTY
};
