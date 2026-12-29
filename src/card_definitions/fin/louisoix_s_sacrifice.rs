pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::ABILITY,
            TargetRule::Spell {
                controller: CastRelation::Any,
                kinds: 0,
                excluded: CREATURE_KIND,
            },
        ])),
        &[Instruction::Counter],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::FilteredCost {
                action: CostAction::Sacrifice,
                any: &[CostMatch::Legendary],
            },
            filter: SacrificeFilter::CREATURE,
        }),
        additional_mana_alternative: Some(ManaCost {
            generic: 2,
            ..ManaCost::ZERO
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
