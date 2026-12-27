pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AddManaSplitScaled {
            first: ChoiceColor::Black,
            second: ChoiceColor::Red,
            amount: AmountValue::SacrificeCostManaValueWithBonus(0),
        }],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter {
                kinds: 1,
                keywords: Keywords::NONE,
                source_only: false,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
