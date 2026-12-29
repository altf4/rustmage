const ALL_CREATURES: BattlefieldFilter = BattlefieldFilter::CREATURE;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::AffectBattlefieldGroup {
                filters: &[ALL_CREATURES],
                predicates: &[TargetPredicate::WithoutSubtype("Dragon")],
                effect: BattlefieldGroupEffect::Damage {
                    amount: AmountValue::ExiledCostManaValue,
                    players: None,
                    target_amount: 0,
                },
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
                ..SacrificeFilter::ANY
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
