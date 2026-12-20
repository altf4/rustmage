pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseCreatureType,
            Instruction::GrowCreaturesOfChosenType {
                power: -3,
                toughness: -3,
            },
        ],
    ),
    ..CardRules::EMPTY
};
