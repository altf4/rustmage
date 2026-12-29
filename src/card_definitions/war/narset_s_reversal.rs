pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(INSTANT_OR_SORCERY)),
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
