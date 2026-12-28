pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(
                PlayerSet::ControllingMulticoloredCreature,
                AmountValue::Fixed(1),
            ),
            Instruction::DestroyCreaturesWithoutKinds(0),
        ],
    ),
    ..CardRules::EMPTY
};
