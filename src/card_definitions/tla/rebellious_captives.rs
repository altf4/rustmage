// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        exhaust: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(generic(6)),
            one(TargetRule::your_permanent(LAND_KIND)),
            &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
                Instruction::AnimateEarthbendTargets,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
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
