// Direct typed behavior; complete Oracle and pinned executable sources reviewed.
const AFFINITY: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::Count(CountFilter {
            subtype: Some("Gate"),
            ..CountFilter::controlled(0)
        }),
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const STATIC_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CostReduction(AFFINITY)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::enters_you(EntryPredicate::subtypes(&["Gate"])),
        },
        &[
            Instruction::may(1),
            Instruction::PutSourceInLibrary {
                origin: crate::engine::Zone::Graveyard,
                position: LibraryPosition::TOP,
            },
        ],
    )],
    static_groups: STATIC_GROUPS,
    ..CardRules::EMPTY
};
