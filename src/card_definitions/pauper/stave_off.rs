pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::ChooseColor,
            Instruction::GrantChosenColorProtection(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
