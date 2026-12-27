pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellKinds {
            kinds: 4 | 8,
            excluded: 0,
        }),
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
