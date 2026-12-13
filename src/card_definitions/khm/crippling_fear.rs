pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseCreatureType,
            Instruction::GrowCreaturesExceptChosenType {
                power: -3,
                toughness: -3,
            },
        ],
    ),
    ..CardRules::EMPTY
};
