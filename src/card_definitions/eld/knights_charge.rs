pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSubtypeAttacks {
            subtype: "Knight",
            exclude: false,
        },
        &[Instruction::lose_and_gain_life(1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            6,
            &[ChoiceColor::White, ChoiceColor::Black],
        ))
        .with_self_sacrifice(),
        &[Instruction::ReturnCreatureSubtypeFromGraveyard("Knight")],
    )],
    ..CardRules::EMPTY
};
