pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::Search(SearchSpec {
                filter: SearchFilter::BasicLand,
                maximum: 2,
                destination: SearchDestination::Battlefield,
                tapped: false,
                reveal: false,
            }),
            Instruction::Skip(1),
            Instruction::Search(SearchSpec {
                filter: SearchFilter::BasicLand,
                maximum: 1,
                destination: SearchDestination::Battlefield,
                tapped: false,
                reveal: false,
            }),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::ZERO),
        kicker_additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 1,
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
