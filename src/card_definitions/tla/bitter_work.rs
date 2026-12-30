pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttackPlayerWithPowerAtLeast(4),
        &[Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility {
        exhaust: true,
        guard: ActivationGuard::OwnTurn,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(generic(4)),
            one(TargetRule::your_permanent(LAND_KIND)),
            &[
                Instruction::AnimateEarthbendTargets,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 4),
                Instruction::RegisterEarthbendReturn,
            ],
        )
    }],
    extras: &CardExtras {
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
