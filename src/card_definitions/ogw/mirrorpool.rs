const fn copy_cost(generic: u32) -> ActivationCost {
    ActivationCost::mana_and_tap(ManaCost {
        generic,
        colored: [0, 0, 0, 0, 0, 1],
    })
    .with_self_sacrifice()
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            copy_cost(2),
            one(TargetRule::your_spell(INSTANT_OR_SORCERY)),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: true,
                exceptions: CopyExceptions::NONE,
            }],
        ),
        ActivatedAbility::battlefield(
            copy_cost(4),
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::copy_tokens(Subject::Targets, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
