// The discount excludes this exact permanent; the grant freezes a deduplicated union.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::OtherControlledExhaustGenericReduction(2)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: GROUPS,
    activated: &[ActivatedAbility {
        exhaust: true,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 4,
            colored: [0, 0, 0, 1, 1, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::affect_group(
                &[
                    BattlefieldFilter::YOUR_CREATURE,
                    BattlefieldFilter {
                        subtype: Some("Vehicle"),
                        ..BattlefieldFilter::YOURS
                    },
                ],
                BattlefieldGroupEffect::Grant(Keywords::TRAMPLE),
            ),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
