// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::SPELL,
                TargetRule::PERMANENT,
            ])),
            TargetSpec::one(TargetRule::Any),
        ]),
        &[
            Instruction::SelectGroup(0),
            Instruction::ReturnSpellToHand,
            Instruction::RETURN_TO_HAND,
            Instruction::SelectGroup(1),
            Instruction::damage(4),
            Instruction::create_tokens(Card(5486), 2),
            Instruction::draw(2),
            Instruction::gain_life(4),
        ],
    ),
    ..CardRules::EMPTY
};
