pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
                .with_self_sacrifice(),
            one(TargetRule::OPPONENT),
            &[Instruction::exile_from_hand(PlayerSet::Targeted, 2)],
        )
    }],
    ..CardRules::EMPTY
};
