pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(3),
            Instruction::MayPutHandLand {
                tapped: true,
                skip: 0,
            },
        ],
    ),
    ..CardRules::EMPTY
};
