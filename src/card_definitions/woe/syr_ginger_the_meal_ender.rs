// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(
                Keywords::TRAMPLE
                    .union(Keywords::HEXPROOF)
                    .union(Keywords::HASTE),
            )
            .when(StatValue::Count(CountFilter::battlefield(
                CastRelation::Opponent,
                PLANESWALKER_KIND,
            ))),
        )],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: ARTIFACT_KIND,
            relation: CastRelation::You,
            subject: DepartureSubject::Other,
            ..DepartureRule::DIES
        }),
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::scry(1),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::SourcePower,
        )],
    )],
    ..CardRules::EMPTY
};
