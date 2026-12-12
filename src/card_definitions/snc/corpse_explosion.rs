pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamageBattlefieldScaled {
            filters: &[BattlefieldFilter {
                kinds: 1 | 64,
                relation: -1,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            amount: AmountValue::ChosenCostCreaturePower,
        }],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ExileGraveyard,
            filter: SacrificeFilter {
                kinds: 1,
                nonland: false,
                source_only: false,
                other: false,
                subtype: None,
                tokens: None,
                artifact_enchantment_or_token: false,
                keywords: Keywords::NONE,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
