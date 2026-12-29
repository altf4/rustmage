pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::MayPayMana {
            cost: generic(1),
            skip: 1,
        },
        Instruction::Skip(1),
        Instruction::SacrificeSource,
    ])],
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    ..CardRules::EMPTY
};
