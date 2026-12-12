pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::ManaValueAtMost {
            base: &object(16 | 1 | 32),
            amount: AmountValue::ChosenX,
            maximum: None,
        })),
        &[Instruction::Exile],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ExileHandForGenericReduction(ChoiceColor::White),
            filter: SacrificeFilter {
                kinds: 0,
                nonland: false,
                other: false,
                source_only: false,
                tokens: None,
                subtype: None,
                keywords: Keywords::NONE,
                artifact_enchantment_or_token: false,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
