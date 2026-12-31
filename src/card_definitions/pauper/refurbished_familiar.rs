const AFFINITY: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    turn: CostTurn::Any,
    guard: StepGuard::Always,
    amount: SpellReductionAmount::Stat {
        value: StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
        factor: 1,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(AFFINITY)],
    }],
    // Every actual discard counts, including a land. Empty hands and
    // prohibited discards leave the opponent without a discard event.
    triggers: &[TriggeredAbility::enters(&[
        Instruction::DiscardOneEachDrawUnlessManaValue {
            players: PlayerSet::Opponent,
            minimum: 0,
        },
    ])],
    ..CardRules::EMPTY
};
