const SCALES: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::CreatureGroupRecipientScaling {
        filters: &[CreatureFilter::OPPONENTS],
        value: StatValue::SourceCounters(CounterKind::Slime),
        stats: Stats {
            power: -1,
            toughness: -1,
        },
    }],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    static_groups: SCALES,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::EACH_END_STEP,
            &[Instruction::put_group_counters(
                BattlefieldGroup::OPPOSING_CREATURES,
                CounterKind::Slime,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                relation: CastRelation::Opponent,
                counters: DepartureCounters::Kind(CounterKind::Slime),
                ..DepartureRule::CREATURE_DIES
            }),
            &[Instruction::create_tokens(Card::from_catalogue_id(7801), 1)],
        ),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Slug"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Blue, ChoiceColor::Black],
            ))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
