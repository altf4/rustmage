pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(5237),
            amount: 2,
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        flashback_additional: Some(AdditionalCost {
            kind: EffectChoiceKind::FilteredCost {
                action: CostAction::TapPermanents(3),
                any: &[CostMatch::Color(ChoiceColor::White)],
            },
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
        flashback_cost: Some(ManaCost::ZERO),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
