const ANY_PERMANENT: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &ANY_PERMANENT,
            predicate: &TargetPredicate::WithoutName("Clever Conjurer"),
        })),
        program: &[Instruction::Untap],
    }],
    ..CardRules::EMPTY
};
