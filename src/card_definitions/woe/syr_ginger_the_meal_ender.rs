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
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            kinds: ARTIFACT_KIND,
            ..DepartureRule::YOUR_OTHER_PERMANENT_DIES
        },
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::scry(1),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(2)).with_self_sacrifice(),
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::SourcePower,
        )],
    )],
    ..CardRules::EMPTY
};
