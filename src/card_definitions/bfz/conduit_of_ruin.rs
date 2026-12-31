pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCast,
        &[
            Instruction::may_if(OptionalCondition::LibraryNotEmpty, 1),
            Instruction::search(SearchSpec {
                filter: SearchFilter::AllOf(&[
                    SearchFilter::CreatureColorCount(0),
                    SearchFilter::ManaValue {
                        minimum: 7,
                        maximum: u64::MAX,
                    },
                ]),
                maximum: 1,
                destination: SearchDestination::Top,
                tapped: false,
                reveal: true,
            }),
        ],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: false,
            filter: CastFilter::Creature,
            amount: SpellReductionAmount::Fixed(2),
            turn: CostTurn::Any,
            guard: StepGuard::exactly(StatValue::CreatureSpellsCastThisTurn, 0),
        })],
    }],
    ..CardRules::EMPTY
};
