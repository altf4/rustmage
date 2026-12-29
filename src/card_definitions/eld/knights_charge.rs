pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSubtypeAttacks {
            subtype: "Knight",
            exclude: false,
        },
        &[
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(
                6,
                &[ChoiceColor::White, ChoiceColor::Black],
            ))
        },
        &[Instruction::ReturnCreatureSubtypeFromGraveyard("Knight")],
    )],
    ..CardRules::EMPTY
};
