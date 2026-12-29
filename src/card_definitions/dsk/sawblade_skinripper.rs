// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::MENACE,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                kinds: CREATURE_KIND | ENCHANTMENT_KIND,
                ..SacrificeFilter::OTHER_CREATURE
            })),
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::PermanentsSacrificedThisTurn, 1),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::PermanentsSacrificedThisTurn,
        ))],
    }],
    ..CardRules::EMPTY
};
