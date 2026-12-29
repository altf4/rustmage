pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_spell(1)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions {
                remove_legendary: true,
                ..CopyExceptions::NONE
            },
        }],
    ),
    ..CardRules::EMPTY
};
