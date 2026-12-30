pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ManaValueLessThanX {
            base: &TargetRule::CREATURE,
            x: None,
        }),
        &[Instruction::SearchCreatureWithTargetName(
            SearchSpec::to_battlefield(SearchFilter::Creature, 1, true),
        )],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ExileHandForGenericReduction(ChoiceColor::Green),
            filter: SacrificeFilter::ANY,
        }),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
