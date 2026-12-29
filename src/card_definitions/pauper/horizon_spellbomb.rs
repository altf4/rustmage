pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::dies(&[
        Instruction::may_pay(&[ResolutionCost::mana(ManaCost::GREEN)], 1),
        Instruction::draw(1),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(2)).with_self_sacrifice(),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::BasicLand,
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
