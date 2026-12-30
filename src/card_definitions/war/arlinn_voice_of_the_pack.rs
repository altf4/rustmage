pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::loyalty(
        -2,
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card::from_catalogue_id(5412), 1)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::ControlledCreatureSubtypeEntryCounters {
                subtypes: &["Wolf", "Werewolf"],
                kind: CounterKind::PlusOne,
                amount: 1,
            },
        ],
    }],
    extras: &CardExtras {
        starting_loyalty: 7,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
