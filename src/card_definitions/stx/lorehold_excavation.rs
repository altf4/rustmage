pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[
            Instruction::mill(PlayerSet::Controller, 1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::MilledCardKinds {
                    any: 2,
                    excluded: 0,
                },
                minimum: 1,
                skip: 2,
            },
            Instruction::gain_life(1),
            Instruction::Skip(1),
            Instruction::damage_players(PlayerSet::Opponent, 1),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyard,
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana(generic(5))
        },
        &[Instruction::create_tapped_tokens(
            Card::from_catalogue_id(5472),
            1,
        )],
    )],
    ..CardRules::EMPTY
};
