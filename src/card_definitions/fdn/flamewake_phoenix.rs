// Direct typed behavior; complete Oracle and pinned executable sources reviewed.
const STATIC_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::AttacksEachCombat],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(
                    StatValue::ControlledCreaturePowerAtLeast {
                        minimum: 4,
                        other: false,
                    },
                    1,
                ),
                event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            },
        },
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::Red],
                ))],
                1,
            ),
            Instruction::ReturnSource(ReturnSpec::OWNER),
        ],
    )],
    static_groups: STATIC_GROUPS,
    ..CardRules::EMPTY
};
