pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    enters: Counters {
        plus_one: 1,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            remove: Some((Some(CounterKind::PlusOne), 1)),
            ..ActivationCost::ZERO
        },
        program: &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::HEXPROOF,
        }],
        targets: TargetPlan::NONE,
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
