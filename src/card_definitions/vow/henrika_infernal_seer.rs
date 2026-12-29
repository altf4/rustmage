pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH.union(Keywords::LIFELINK)),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 2, 0, 0, 0],
            mana_component: true,
            tap: false,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_CREATURES,
            predicates: &[TargetPredicate::AnyKeyword(
                Keywords::FLYING.union(Keywords::DEATHTOUCH.union(Keywords::LIFELINK)),
            )],
            effect: BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 0,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::NONE,
            },
        }],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
    }],
    ..CardRules::EMPTY
};
