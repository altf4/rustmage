pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GrowScaled {
            subject: Subject::Targets,
            amount: AmountValue::PaidAdditionalCostCount,
            power: 2,
            toughness: 2,
        }],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeRange { minimum: 0 },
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
