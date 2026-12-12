pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 64)),
        &[
            Instruction::DamageScaled(AmountValue::ChosenX),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ExileHandForGenericReduction(ChoiceColor::Black),
            filter: SacrificeFilter {
                kinds: 0,
                other: false,
                keywords: Keywords::NONE,
                nonland: false,
                source_only: false,
                tokens: None,
                subtype: None,
                artifact_enchantment_or_token: false,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
