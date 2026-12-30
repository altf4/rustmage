pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::scry(1), Instruction::draw(1)]),
        TriggeredAbility::dies(&[Instruction::ShuffleDepartedSourceIntoOwnerLibrary]),
    ],
    activated: &[ActivatedAbility::FOOD],
    ..CardRules::EMPTY
};
