pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5302),
                amount: 2,
                tapped: false,
            },
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Discard,
            filter: SacrificeFilter {
                kinds: 0,
                other: false,
                subtype: None,
                source_only: false,
                nonland: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                keywords: Keywords::NONE,
            },
        }),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
