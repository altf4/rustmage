pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(2)).with_self_sacrifice(),
        &[Instruction::search(SearchSpec {
            filter: SearchFilter::AnyOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Gate")]),
            maximum: 2,
            destination: SearchDestination::BattlefieldThenHand { battlefield: 1 },
            tapped: true,
            reveal: true,
        })],
    )],
    ..CardRules::EMPTY
};
