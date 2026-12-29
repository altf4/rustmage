pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            },
            one(TargetRule::OPPONENT),
            &[Instruction::exile_from_hand(PlayerSet::Targeted, 2)],
        )
    }],
    ..CardRules::EMPTY
};
