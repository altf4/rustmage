pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green])),
        &[
            Instruction::ActivationXWithMinimum {
                symbols: 2,
                minimum: 0,
            },
            Instruction::Monstrosity(AmountValue::ChosenX),
        ],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesMonstrous,
        &[Instruction::CreateSizedTokenBatch {
            token: Card::from_catalogue_id(19574),
            size_and_count: AmountValue::ChosenX,
        }],
    )],
    ..CardRules::EMPTY
};
