pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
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
