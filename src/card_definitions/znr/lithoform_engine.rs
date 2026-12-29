const fn copy_activation(
    amount: u32,
    target: TargetRule,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(amount))
        },
        one(target),
        program,
    )
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        copy_activation(
            2,
            TargetRule::YOUR_ABILITY,
            &[Instruction::CopyTargetAbility { group: 0 }],
        ),
        copy_activation(
            3,
            TargetRule::your_spell(INSTANT_OR_SORCERY),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: true,
                exceptions: CopyExceptions::NONE,
            }],
        ),
        copy_activation(
            4,
            TargetRule::your_spell(PERMANENT_KINDS & !2),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: false,
                exceptions: CopyExceptions::NONE,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
