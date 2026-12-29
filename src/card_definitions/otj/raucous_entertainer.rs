// Complete typed behavior from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            filters: &[BattlefieldFilter::YOUR_CREATURE],
            predicates: &[TargetPredicate::EnteredBattlefieldThisTurn],
            effect: BattlefieldGroupEffect::AddCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
            },
        }],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
