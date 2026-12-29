pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(2),
                    filter: SacrificeFilter::CREATURE,
                }),
                ..ActivationCost::ZERO
            },
            one(TargetRule::Ability {
                controller: CastRelation::You,
                triggered_only: true,
            }),
            &[Instruction::CopyTargetAbility { group: 0 }],
        )
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::White, ChoiceColor::Red]),
            ManaCost::with_symbols(1, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
