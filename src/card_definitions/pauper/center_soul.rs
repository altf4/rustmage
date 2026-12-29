pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::ChooseColor,
            Instruction::GrantChosenColorProtection(Subject::Targets),
        ],
    ),
    keywords: Keywords::REBOUND,
    ..CardRules::EMPTY
};
