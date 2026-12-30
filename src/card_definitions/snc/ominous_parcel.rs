pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(2)).with_self_sacrifice(),
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::BasicLand,
                1,
            ))],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(5)).with_self_sacrifice(),
            one(TargetRule::CREATURE),
            &[Instruction::damage(4)],
        ),
    ],
    ..CardRules::EMPTY
};
