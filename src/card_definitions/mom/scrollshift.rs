pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::your_permanent(1 | 16 | 32)),
        &[
            Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
