pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green]))
            .with_self_sacrifice(),
        one(TargetRule::ARTIFACT),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
