pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::ChooseColor,
            Instruction::GrantChosenColorProtection(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
