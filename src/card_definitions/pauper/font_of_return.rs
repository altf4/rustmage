pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black]))
            .with_self_sacrifice(),
        TargetPlan::up_to(3, TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};
