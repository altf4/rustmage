const ALL_CREATURES: BattlefieldFilter = BattlefieldFilter {
    kinds: 1,
    relation: -1,
    nonland: false,
    tapped: None,
    without: Keywords::NONE,
    subtype: None,
    max_mana: u32::MAX,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DamageBattlefieldExceptSubtypeScaled {
                filters: &[ALL_CREATURES],
                excluded_subtype: "Dragon",
                amount: AmountValue::ExiledCostManaValue,
            },
            Instruction::ExileDamagedIfDiesThisTurn,
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ExileGraveyardRememberManaValue,
            filter: SacrificeFilter {
                kinds: 4 | 8,
                source_only: false,
                other: false,
                tokens: None,
                nonland: false,
                keywords: Keywords::NONE,
                subtype: None,
                artifact_enchantment_or_token: false,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
