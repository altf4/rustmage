// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Draw a card. Empower Jace 2.",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::draw(1),
                Instruction::EnsureJaceToken,
                Instruction::EmpowerJace(AmountValue::Fixed(2)),
            ],
        },
        SpellMode {
            text: "Return target spell or creature to its owner's hand.",
            targets: one(TargetRule::Union(&[
                TargetRule::SPELL,
                TargetRule::CREATURE,
            ])),
            program: &[Instruction::ReturnSpellToHand, Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Creatures you control get +1/+2 until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                1,
                2,
            )],
        },
    ]),
    ..CardRules::EMPTY
};
