pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White]))
            .with_self_sacrifice(),
        one(TargetRule::ENCHANTMENT),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
