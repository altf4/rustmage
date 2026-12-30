pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5346),
        1,
    )])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(3, &[ChoiceColor::Black]))
            .with_self_sacrifice(),
        TargetPlan::up_to(2, TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};
