pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Tap,
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
