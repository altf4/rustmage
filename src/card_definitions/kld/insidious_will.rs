pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target spell",
            targets: one(TargetRule::SPELL),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Choose new targets for target spell",
            targets: one(TargetRule::SPELL),
            program: &[Instruction::ChangeTargetSpellTargets],
        },
        SpellMode {
            text: "Copy target instant or sorcery spell",
            targets: one(TargetRule::spell(INSTANT_OR_SORCERY)),
            program: &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: true,
                exceptions: CopyExceptions::NONE,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
