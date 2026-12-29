pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::RETURN_TO_HAND],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
