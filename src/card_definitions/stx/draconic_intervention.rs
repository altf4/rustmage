pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[TargetPredicate::WithoutSubtype("Dragon")],
                effect: BattlefieldGroupEffect::Damage {
                    amount: AmountValue::ExiledCostManaValue,
                    players: GroupDamagePlayers::None,
                    target_amount: 0,
                    exile_if_dies: Some(DamageExile::Creatures),
                },
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ExileGraveyardRememberManaValue,
            filter: SacrificeFilter {
                kinds: INSTANT_OR_SORCERY,
                ..SacrificeFilter::ANY
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
