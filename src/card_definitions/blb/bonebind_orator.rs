pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black]))
            },
            one(TargetRule::other_in_your_graveyard(CREATURE_KIND)),
            &[Instruction::RETURN_TO_HAND],
        )
    }],
    ..CardRules::EMPTY
};
