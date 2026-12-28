pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Subtype("Elf"),
            },
            TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Subtype("Soldier"),
            },
        ])),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            power: 2,
            toughness: 2,
        }],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
