const PREVENT: ReplacementSpec = ReplacementSpec::PreventSelfDamageRemovingCounters {
    kind: CounterKind::PlusOne,
    ability: 0,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PREVENT)],
    }],
    extras: &CardExtras {
        replacement_effects: &[PREVENT],
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ChosenX(CounterKind::PlusOne),
        }],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        program: &[Instruction::DamageScaled(
            AmountValue::CountersRemovedByPrevention,
        )],
    }],
    ..CardRules::EMPTY
};
