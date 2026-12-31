const BOUNCE: TargetRule = TargetRule::Union(&[TargetRule::SPELL, TargetRule::CREATURE]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return target spell or creature to its owner's hand",
            targets: one(BOUNCE),
            program: &[Instruction::ReturnSpellToHand, Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Deal 2 damage to a creature or planeswalker and exile it if it would die",
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::damage(2), Instruction::ExileIfDiesThisTurn],
        },
        SpellMode {
            text: "Return a spell or creature and deal damage",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(BOUNCE),
                TargetSpec::one(TargetRule::CREATURE_OR_PLANESWALKER),
            ]),
            program: &[
                Instruction::ReturnSpellToHand,
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::damage(2),
                Instruction::ExileIfDiesThisTurn,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
