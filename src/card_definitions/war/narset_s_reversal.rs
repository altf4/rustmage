pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(4 | 8)),
        &[
            Instruction::CopyTargetSpell {
                group: 0,
                retarget: true,
                exceptions: CopyExceptions::NONE,
            },
            Instruction::ReturnSpellToHand,
        ],
    ),
    ..CardRules::EMPTY
};
