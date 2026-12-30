pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, -3, 0),
            Instruction::ensure_army(Card::from_catalogue_id(15270)),
            Instruction::amass(&["Orc"], 1),
        ],
    ),
    ..CardRules::EMPTY
};
