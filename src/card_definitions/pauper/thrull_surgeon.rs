pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
                .with_self_sacrifice(),
            one(TargetRule::PLAYER),
            &[Instruction::LookTargetHandDiscard],
        )
    }],
    ..CardRules::EMPTY
};
