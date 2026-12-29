const SOUL_BONUS: ScalingModifier =
    ScalingModifier::attached_creature(StatValue::SourceCounters(CounterKind::Soul), 1, 1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(SOUL_BONUS)],
    }],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Soul, 1)],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::AttachedToSource,
            ..DepartureRule::CREATURE_DIES
        }),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Soul,
            1,
        )],
    )],
    activated: &[ActivatedAbility::equip(generic(1))],
    ..CardRules::EMPTY
};
