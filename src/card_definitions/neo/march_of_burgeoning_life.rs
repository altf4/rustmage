pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::ManaValueLessThanX {
            base: &TargetRule::Creature,
            x: None,
        })),
        &[Instruction::SearchCreatureWithTargetName(
            SearchSpec::to_battlefield(SearchFilter::Creature, 1, true),
        )],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ExileHandForGenericReduction(ChoiceColor::Green),
            filter: SacrificeFilter {
                kinds: 0,
                nonland: false,
                other: false,
                source_only: false,
                tokens: None,
                subtype: None,
                keywords: Keywords::NONE,
                artifact_enchantment_or_token: false,
            },
        }),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
