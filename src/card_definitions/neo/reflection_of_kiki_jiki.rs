pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OTHER_CREATURE_YOU_CONTROL,
            predicate: &TargetPredicate::Nonlegendary,
        }),
        program: &[Instruction::CreateCopyWithExceptionsAndDelayedSacrifice(
            CopyExceptions {
                add_keywords: Keywords::HASTE,
                ..CopyExceptions::NONE
            },
        )],
        guard: ActivationGuard::Always,
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
