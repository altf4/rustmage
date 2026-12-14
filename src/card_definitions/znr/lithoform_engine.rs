const fn copy_activation(
    generic: u32,
    target: TargetRule,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic,
            tap: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(target),
        program,
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        copy_activation(
            2,
            TargetRule::YourAbility,
            &[Instruction::CopyTargetAbility { group: 0 }],
        ),
        copy_activation(
            3,
            TargetRule::YourSpellKinds { kinds: 4 | 8 },
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: true,
                exceptions: CopyExceptions::NONE,
            }],
        ),
        copy_activation(
            4,
            TargetRule::SpellKindsControlled {
                kinds: 1 | 16 | 32 | 64 | 256,
                excluded: 0,
                relation: 0,
            },
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: false,
                exceptions: CopyExceptions::NONE,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
