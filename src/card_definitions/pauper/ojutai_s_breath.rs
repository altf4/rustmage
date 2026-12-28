pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Tap,
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    ),
    keywords: Keywords::REBOUND,
    ..CardRules::EMPTY
};
